//! Spawning setup/check/game processes with streamed output and process-group cancellation.

use std::io::{BufRead, BufReader};
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

#[derive(Debug)]
pub enum Event {
    Line(String),
    Exited(Option<i32>),
}

pub struct Process {
    pid: i32,
    events: Receiver<Event>,
    exited: Arc<AtomicBool>,
}

impl Drop for Process {
    fn drop(&mut self) {
        // Closing the launcher must not leave a setup/cargo tree or the game behind.
        if !self.exited.load(Ordering::Relaxed) {
            self.terminate();
        }
    }
}

impl Process {
    pub fn spawn(mut command: Command) -> std::io::Result<Self> {
        command.stdout(Stdio::piped()).stderr(Stdio::piped());
        // A new process group lets one Stop reach the shell's children (cargo, rustc, the game).
        // SAFETY: `setpgid` only mutates the forked child before exec and is async-signal-safe.
        unsafe {
            command.pre_exec(|| {
                if libc::setpgid(0, 0) == -1 {
                    return Err(std::io::Error::last_os_error());
                }
                Ok(())
            });
        }
        let mut child = command.spawn()?;
        let pid = child.id() as i32;
        let exited = Arc::new(AtomicBool::new(false));
        let waiter_exited = Arc::clone(&exited);
        let (tx, events) = mpsc::channel();

        let mut readers = Vec::new();
        for pipe in [
            child
                .stdout
                .take()
                .map(|p| Box::new(p) as Box<dyn std::io::Read + Send>),
            child
                .stderr
                .take()
                .map(|p| Box::new(p) as Box<dyn std::io::Read + Send>),
        ]
        .into_iter()
        .flatten()
        {
            let tx = tx.clone();
            readers.push(std::thread::spawn(move || {
                for line in BufReader::new(pipe).lines() {
                    let Ok(line) = line else { break };
                    if tx.send(Event::Line(line)).is_err() {
                        break;
                    }
                }
            }));
        }

        std::thread::spawn(move || {
            let code = child.wait().ok().and_then(|s| s.code());
            // Every line arrives before the exit event.
            for reader in readers {
                let _ = reader.join();
            }
            waiter_exited.store(true, Ordering::Relaxed);
            let _ = tx.send(Event::Exited(code));
        });

        Ok(Self {
            pid,
            events,
            exited,
        })
    }

    pub fn try_recv(&self) -> Option<Event> {
        self.events.try_recv().ok()
    }

    pub fn recv_timeout(&self, timeout: Duration) -> Option<Event> {
        self.events.recv_timeout(timeout).ok()
    }

    /// Asks the whole process group to stop; `cargo` and `rustc` children must not outlive the shell.
    pub fn terminate(&self) {
        // SAFETY: `kill(2)` only takes integers; a negative pid addresses our own process group.
        unsafe {
            libc::kill(-self.pid, libc::SIGTERM);
        }
    }

    pub fn kill(&self) {
        // SAFETY: as in `terminate`.
        unsafe {
            libc::kill(-self.pid, libc::SIGKILL);
        }
    }
}

/// Whether the native game is already running (its process name is `s4play`).
pub fn game_running() -> bool {
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return false;
    };
    entries.flatten().any(|entry| {
        let name = entry.file_name();
        if !name.to_string_lossy().bytes().all(|b| b.is_ascii_digit()) {
            return false;
        }
        std::fs::read_to_string(entry.path().join("comm")).is_ok_and(|comm| comm.trim() == "s4play")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sh(script: &str) -> Command {
        let mut command = Command::new("sh");
        command.arg("-c").arg(script);
        command
    }

    fn collect(process: &Process) -> (Vec<String>, Option<i32>) {
        let mut lines = Vec::new();
        loop {
            match process.recv_timeout(Duration::from_secs(5)) {
                Some(Event::Line(line)) => lines.push(line),
                Some(Event::Exited(code)) => return (lines, code),
                None => panic!("process did not finish; lines so far: {lines:?}"),
            }
        }
    }

    #[test]
    fn streams_output_and_reports_the_exit_code() {
        let process = Process::spawn(sh("printf 'one\\ntwo\\n'; exit 7")).unwrap();
        let (lines, code) = collect(&process);
        assert!(lines.contains(&"one".to_string()), "{lines:?}");
        assert!(lines.contains(&"two".to_string()), "{lines:?}");
        assert_eq!(code, Some(7));
    }

    #[test]
    fn terminate_kills_the_group() {
        let process = Process::spawn(sh("sleep 30")).unwrap();
        std::thread::sleep(Duration::from_millis(100));
        process.terminate();
        match process.recv_timeout(Duration::from_secs(3)) {
            Some(Event::Exited(_)) => {}
            other => panic!("expected exit after terminate, got {other:?}"),
        }
    }

    #[test]
    fn missing_program_is_an_error() {
        let command = Command::new("/definitely/not/a/program");
        assert!(Process::spawn(command).is_err());
    }

    #[test]
    fn stderr_is_streamed_too() {
        let process = Process::spawn(sh("printf 'err\\n' >&2")).unwrap();
        let (lines, code) = collect(&process);
        assert!(lines.contains(&"err".to_string()), "{lines:?}");
        assert_eq!(code, Some(0));
    }
}
