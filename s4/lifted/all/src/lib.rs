//! Every lifted module, with the module each dispatcher belongs to (the names match the images
//! the host loads, so the host can give every dispatcher its address range).

/// The dispatchers of all lifted modules, with the module each one belongs to.
pub fn dispatchers() -> Vec<(&'static str, s4_x86::Dispatch)> {
    vec![
        // The engine's own calls dominate; its dispatcher is tried before the others'.
        ("GfxEngine.dll", lifted_gfxengine::dispatch),
        ("S4_Main.exe", lifted_s4main::dispatch),
        ("GuiEngine2.dll", lifted_guiengine2::dispatch),
        ("SoundEngine.dll", lifted_soundengine::dispatch),
        ("EventEngine.dll", lifted_eventengine::dispatch),
        ("MapAccess.dll", lifted_mapaccess::dispatch),
        ("SaveGameAccess.dll", lifted_savegameaccess::dispatch),
        ("VideoEngine.dll", lifted_videoengine::dispatch),
        ("S4_BBGCClient.dll", lifted_s4bbgcclient::dispatch),
        ("BB_Support.dll", lifted_bbsupport::dispatch),
        ("EconomyAI.dll", lifted_economyai::dispatch),
        ("MapGenerator.dll", lifted_mapgenerator::dispatch),
        ("RTComp.dll", lifted_rtcomp::dispatch),
        ("Utility.dll", lifted_utility::dispatch),
        ("MSVCRT.DLL", lifted_msvcrt::dispatch),
        ("MSVCP60.dll", lifted_msvcp60::dispatch),
        ("MSVCIRT.DLL", lifted_msvcirt::dispatch),
        ("binkw32.dll", lifted_binkw32::dispatch),
    ]
}
