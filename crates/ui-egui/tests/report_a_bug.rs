//! Help › Report a Bug. A test binary of its own: the page is one switch for the whole process.

use cadcraft_engine::Session;
use cadcraft_ui_egui::{CadApp, Services, menus};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use serde_json::json;

#[test]
fn report_a_bug_opens_from_help_stops_commands_and_closes_for_unsaved_work() {
    let mut app = CadApp::new(Session::default(), Services::default());
    app.run("new", json!({})).unwrap();
    app.ui.start_tab = false;
    let (_, help) = menus::tree(&app).into_iter().find(|(menu, _)| menu == "Help").unwrap();
    assert!(help.iter().any(|e| matches!(e, menus::Entry::Item { label, id, enabled: true, .. } if label == "Report a Bug" && id == "ui.reportbug")));
    menus::activate(&mut app, "ui.reportbug");
    assert!(craft_publik::report::is_open());

    // The menu bar of a Mac: no command runs beneath the page, and Select All is for its text.
    let ctx = egui::Context::default();
    menus::activate_native(&mut app, &ctx, "ui.start");
    assert!(!app.ui.start_tab);
    menus::activate_native(&mut app, &ctx, "selectall");
    let select_all = |e: &egui::Event| matches!(e, egui::Event::Key { key: egui::Key::A, pressed: true, modifiers, .. } if modifiers.command);
    assert!(ctx.input(|i| i.events.iter().any(select_all)));

    app.run("line", json!({"points": [[0.0, 0.0], [10.0, 0.0]]})).unwrap();
    assert!(app.request_quit());
    assert!(app.close_prompt().is_some() && !craft_publik::report::is_open());
}

/// In the smallest window the button is in the title row, and a long drawing name ends before it.
#[test]
fn report_a_bug_button_covers_nothing_in_the_smallest_window() {
    let mut app = CadApp::new(Session::default(), Services::default());
    app.run("new", json!({})).unwrap();
    app.ui.start_tab = false;
    app.integrated_titlebar = true;
    app.session.state_mut().unwrap().title = format!("{}.dwg", "long name ".repeat(30));
    // The app gets 900 x 560: the harness keeps a margin of 8 points on each side.
    let mut h = Harness::builder().with_size(egui::vec2(916.0, 576.0)).build_ui_state(|ui, app: &mut CadApp| app.ui(ui), app);
    h.run_steps(5);
    let button = h.get_by_label("Report a Bug").rect();
    assert!(button.right() <= 908.0 && button.bottom() <= 36.0, "{button}");
    let title = h.output().shapes.iter().find_map(|s| match &s.shape {
        egui::Shape::Text(t) if t.galley.text().starts_with("CADCraft  ") => Some(t.visual_bounding_rect()),
        _ => None,
    });
    assert!(title.is_some_and(|t| t.right() <= button.left()), "{title:?} {button}");
}
