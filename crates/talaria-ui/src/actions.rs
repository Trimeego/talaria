//! Keyboard actions and the bindings that trigger them. Text editing follows macOS conventions.

use gpui::{actions, App, KeyBinding, Menu, MenuItem, OsAction};

/// Chooses the update channel (Settings → General). Handled by the app, as CheckForUpdates is.
#[derive(Clone, PartialEq, gpui::Action)]
#[action(namespace = talaria, no_json)]
pub struct SetBetaUpdates {
    pub on: bool,
}

actions!(
    talaria,
    [
        Quit,
        NewSession,
        NewSessionInFolder,
        ExportMarkdown,
        ExportJson,
        ExportHtml,
        FindSessions,
        CommandPalette,
        InstallCli,
        About,
        Settings,
        GetStarted,
        TakeTour,
        ReportIssue,
        CheckForUpdates,
        SwitchProfile,
        ToggleSidebar,
        SwapSidebar,
        CloseWindow,
        Minimize,
        Zoom,
        // terminal panes (ADR 0012)
        SplitRight,
        SplitDown,
        ZoomPane,
        FocusPaneLeft,
        FocusPaneRight,
        FocusPaneUp,
        FocusPaneDown,
        NextPane,
        PreviousPane,
        GrowPaneLeft,
        GrowPaneRight,
        GrowPaneUp,
        GrowPaneDown,
        // find in a terminal
        FindInTerminal,
        FindNext,
        FindPrevious,
        // text editing
        Backspace,
        Delete,
        DeleteWordBack,
        DeleteToLineStart,
        Left,
        Right,
        Up,
        Down,
        SelectLeft,
        SelectRight,
        SelectUp,
        SelectDown,
        WordLeft,
        WordRight,
        SelectWordLeft,
        SelectWordRight,
        LineStart,
        LineEnd,
        SelectLineStart,
        SelectLineEnd,
        DocStart,
        DocEnd,
        SelectDocStart,
        SelectDocEnd,
        SelectAll,
        Cut,
        Copy,
        Paste,
        Undo,
        Redo,
        Submit,
        Tab,
        TabPrev,
        Newline,
        Interrupt,
    ]
);

/// Registers key bindings and the menu bar. Call once at startup.
pub fn init(cx: &mut App) {
    let c = Some("Composer");
    let t = Some("Terminal");
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, c),
        KeyBinding::new("shift-backspace", Backspace, c),
        KeyBinding::new("delete", Delete, c),
        KeyBinding::new("alt-backspace", DeleteWordBack, c),
        KeyBinding::new("cmd-backspace", DeleteToLineStart, c),
        KeyBinding::new("left", Left, c),
        KeyBinding::new("right", Right, c),
        KeyBinding::new("up", Up, c),
        KeyBinding::new("down", Down, c),
        KeyBinding::new("shift-left", SelectLeft, c),
        KeyBinding::new("shift-right", SelectRight, c),
        KeyBinding::new("shift-up", SelectUp, c),
        KeyBinding::new("shift-down", SelectDown, c),
        KeyBinding::new("alt-left", WordLeft, c),
        KeyBinding::new("alt-right", WordRight, c),
        KeyBinding::new("alt-shift-left", SelectWordLeft, c),
        KeyBinding::new("alt-shift-right", SelectWordRight, c),
        KeyBinding::new("cmd-left", LineStart, c),
        KeyBinding::new("cmd-right", LineEnd, c),
        KeyBinding::new("ctrl-a", LineStart, c),
        KeyBinding::new("ctrl-e", LineEnd, c),
        KeyBinding::new("home", LineStart, c),
        KeyBinding::new("end", LineEnd, c),
        KeyBinding::new("cmd-shift-left", SelectLineStart, c),
        KeyBinding::new("cmd-shift-right", SelectLineEnd, c),
        KeyBinding::new("cmd-up", DocStart, c),
        KeyBinding::new("cmd-down", DocEnd, c),
        KeyBinding::new("cmd-shift-up", SelectDocStart, c),
        KeyBinding::new("cmd-shift-down", SelectDocEnd, c),
        KeyBinding::new("cmd-a", SelectAll, c),
        KeyBinding::new("cmd-x", Cut, c),
        KeyBinding::new("cmd-c", Copy, c),
        KeyBinding::new("cmd-v", Paste, c),
        KeyBinding::new("cmd-z", Undo, c),
        KeyBinding::new("cmd-shift-z", Redo, c),
        KeyBinding::new("enter", Submit, c),
        KeyBinding::new("tab", Tab, c),
        KeyBinding::new("shift-tab", TabPrev, c),
        KeyBinding::new("shift-enter", Newline, c),
        KeyBinding::new("escape", Interrupt, c),
        // transcript text (select_text)
        KeyBinding::new("cmd-c", Copy, Some("Transcript")),
        KeyBinding::new("cmd-a", SelectAll, Some("Transcript")),
        // window and app
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-n", NewSession, None),
        KeyBinding::new("cmd-shift-n", NewSessionInFolder, None),
        KeyBinding::new("cmd-f", FindSessions, None),
        KeyBinding::new("cmd-k", CommandPalette, None),
        KeyBinding::new("cmd-,", Settings, None),
        KeyBinding::new("cmd-shift-p", SwitchProfile, None),
        KeyBinding::new("cmd-b", ToggleSidebar, None),
        KeyBinding::new("cmd-\\", SwapSidebar, None),
        KeyBinding::new("cmd-w", CloseWindow, None),
        KeyBinding::new("cmd-m", Minimize, None),
        // Talaria's terminals, as Ghostty binds them; only while a terminal has the keyboard.
        KeyBinding::new("cmd-d", SplitRight, t),
        KeyBinding::new("cmd-shift-d", SplitDown, t),
        KeyBinding::new("cmd-shift-enter", ZoomPane, t),
        KeyBinding::new("cmd-alt-left", FocusPaneLeft, t),
        KeyBinding::new("cmd-alt-right", FocusPaneRight, t),
        KeyBinding::new("cmd-alt-up", FocusPaneUp, t),
        KeyBinding::new("cmd-alt-down", FocusPaneDown, t),
        KeyBinding::new("cmd-]", NextPane, t),
        KeyBinding::new("cmd-[", PreviousPane, t),
        KeyBinding::new("cmd-ctrl-left", GrowPaneLeft, t),
        KeyBinding::new("cmd-ctrl-right", GrowPaneRight, t),
        KeyBinding::new("cmd-ctrl-up", GrowPaneUp, t),
        KeyBinding::new("cmd-ctrl-down", GrowPaneDown, t),
        // Find in a terminal's text and scrollback (`TerminalView`), from the terminal or its find
        // field; ⌘F anywhere else finds sessions.
        KeyBinding::new("cmd-f", FindInTerminal, t),
        KeyBinding::new("cmd-g", FindNext, t),
        KeyBinding::new("cmd-shift-g", FindPrevious, t),
        KeyBinding::new("cmd-f", FindInTerminal, Some("TerminalFind")),
        KeyBinding::new("cmd-g", FindNext, Some("TerminalFind")),
        KeyBinding::new("cmd-shift-g", FindPrevious, Some("TerminalFind")),
    ]);

    cx.on_action(|_: &Quit, cx| cx.quit());
    // Closing the main window ends the app (a dashboard's own window with it): there is nothing to
    // reopen into yet.
    cx.on_window_closed(|cx| {
        if !cx
            .windows()
            .iter()
            .any(|h| h.downcast::<crate::Root>().is_some())
        {
            cx.quit();
        }
    })
    .detach();

    cx.set_menus(vec![
        Menu {
            name: "Talaria".into(),
            items: vec![
                MenuItem::action("About Talaria", About),
                // Handled by the app when Sparkle is in the bundle; greyed out otherwise.
                MenuItem::action("Check for Updates…", CheckForUpdates),
                MenuItem::separator(),
                MenuItem::action("Settings…", Settings),
                MenuItem::action("Install Command Line Tool…", InstallCli),
                MenuItem::separator(),
                MenuItem::os_submenu("Services", gpui::SystemMenuType::Services),
                MenuItem::separator(),
                MenuItem::action("Quit Talaria", Quit),
            ],
        },
        Menu {
            name: "File".into(),
            items: vec![
                MenuItem::action("New Session", NewSession),
                MenuItem::action("New Session in Folder…", NewSessionInFolder),
                MenuItem::separator(),
                MenuItem::action("Find Sessions", FindSessions),
                MenuItem::separator(),
                MenuItem::action("Export as Markdown…", ExportMarkdown),
                MenuItem::action("Export as JSON…", ExportJson),
                MenuItem::action("Export as HTML…", ExportHtml),
                MenuItem::separator(),
                MenuItem::action("Close Window", CloseWindow),
            ],
        },
        Menu {
            name: "Edit".into(),
            items: vec![
                MenuItem::os_action("Undo", Undo, OsAction::Undo),
                MenuItem::os_action("Redo", Redo, OsAction::Redo),
                MenuItem::separator(),
                MenuItem::os_action("Cut", Cut, OsAction::Cut),
                MenuItem::os_action("Copy", Copy, OsAction::Copy),
                MenuItem::os_action("Paste", Paste, OsAction::Paste),
                MenuItem::os_action("Select All", SelectAll, OsAction::SelectAll),
            ],
        },
        Menu {
            name: "View".into(),
            items: vec![
                MenuItem::action("Toggle Sidebar", ToggleSidebar),
                MenuItem::action("Move Sidebar to the Other Side", SwapSidebar),
            ],
        },
        Menu {
            name: "Terminal".into(),
            items: vec![
                MenuItem::action("Split Right", SplitRight),
                MenuItem::action("Split Down", SplitDown),
                MenuItem::action("Zoom Pane", ZoomPane),
                MenuItem::separator(),
                MenuItem::action("Find…", FindInTerminal),
                MenuItem::action("Find Next", FindNext),
                MenuItem::action("Find Previous", FindPrevious),
                MenuItem::separator(),
                MenuItem::action("Next Pane", NextPane),
                MenuItem::action("Previous Pane", PreviousPane),
                MenuItem::action("Pane to the Left", FocusPaneLeft),
                MenuItem::action("Pane to the Right", FocusPaneRight),
                MenuItem::action("Pane Above", FocusPaneUp),
                MenuItem::action("Pane Below", FocusPaneDown),
            ],
        },
        Menu {
            name: "Go".into(),
            items: vec![
                MenuItem::action("Command Palette…", CommandPalette),
                MenuItem::action("Switch Profile…", SwitchProfile),
            ],
        },
        Menu {
            name: "Window".into(),
            items: vec![
                MenuItem::action("Minimize", Minimize),
                MenuItem::action("Zoom", Zoom),
            ],
        },
        Menu {
            name: "Help".into(),
            items: vec![
                MenuItem::action("Get Started", GetStarted),
                MenuItem::action("Take the Tour", TakeTour),
                MenuItem::separator(),
                MenuItem::action("Report an Issue…", ReportIssue),
            ],
        },
    ]);
}
