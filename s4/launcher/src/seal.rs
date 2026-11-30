//! The signature readiness seal: an iron ring with three state gems around the primary action.

use crate::app::Message;
use crate::theme;
use iced::widget::canvas::{Frame, Geometry, Path, Program, Stroke};
use iced::{Color, Point, Rectangle, Renderer, Theme, Vector, mouse};

pub struct Seal {
    pub gems: [Color; 3],
    pub danger: bool,
}

impl Program<Message> for Seal {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let center = Point::new(bounds.width / 2.0, bounds.height / 2.0);
        let radius = bounds.width.min(bounds.height) / 2.0 - 1.0;

        frame.fill(
            &Path::circle(center + Vector::new(0.0, 3.0), radius),
            Color {
                a: 0.45,
                ..Color::BLACK
            },
        );
        frame.fill(&Path::circle(center, radius), theme::IRON);
        frame.stroke(
            &Path::circle(center, radius - 1.0),
            Stroke::default()
                .with_color(Color {
                    a: 0.55,
                    ..theme::GOLD_DARK
                })
                .with_width(1.5),
        );
        frame.fill(&Path::circle(center, radius - 4.0), theme::GOLD_DARK);
        frame.fill(&Path::circle(center, radius - 7.0), theme::STONE);
        frame.stroke(
            &Path::circle(center, radius - 7.0),
            Stroke::default().with_color(theme::GOLD).with_width(1.0),
        );

        // Eight rivets around the ring.
        for i in 0..8 {
            let angle = i as f32 * std::f32::consts::TAU / 8.0;
            let at = center + Vector::new(angle.cos(), angle.sin()) * (radius - 5.0);
            frame.fill(&Path::circle(at, 2.6), theme::GOLD);
            frame.fill(&Path::circle(at, 1.15), theme::IRON);
        }

        // The central disk is the entrance itself; the button above is only the hit area.
        let disk = radius - 24.0;
        let (outer, middle, light) = if self.danger {
            (
                Color::from_rgb(0.30, 0.10, 0.07),
                Color::from_rgb(0.55, 0.23, 0.16),
                Color::from_rgb(0.43, 0.16, 0.11),
            )
        } else {
            (theme::GOLD_DARK, theme::GOLD, theme::GOLD_LIGHT)
        };
        frame.fill(&Path::circle(center, disk + 2.0), outer);
        frame.fill(&Path::circle(center, disk - 2.0), middle);
        frame.fill(&Path::circle(center, disk - 8.0), light);

        // Three gems at the crown: game, version, build.
        for (i, color) in self.gems.iter().enumerate() {
            let angle = -std::f32::consts::FRAC_PI_2 + (i as f32 - 1.0) * 0.28;
            let at = center + Vector::new(angle.cos(), angle.sin()) * (radius - 4.5);
            frame.fill(&Path::circle(at, 4.4), theme::IRON);
            frame.fill(&Path::circle(at, 3.5), *color);
        }

        vec![frame.into_geometry()]
    }
}

pub fn view(gems: [Color; 3], danger: bool) -> iced::widget::Canvas<Seal, Message> {
    iced::widget::canvas::Canvas::new(Seal { gems, danger })
        .width(196)
        .height(196)
}
