use super::*;

fn view(screen: Value, layout: Value) -> Value {
    json!({"store": {"screens": {"a": screen}, "screenDefaults": {}}, "layouts": {"a": layout}, "sharedLayout": {}})
}

#[test]
fn a_screen_reads_its_own_value_then_the_defaults() {
    let shared = json!({"store": {"screens": {}, "screenDefaults": {"edge": "left"}}, "layouts": {}, "sharedLayout": {"style": {"width": 600}}});
    let screen = Screen::new(&shared, "a", false);
    assert!(screen.mode() == Mode::Simple);
    assert!(Screen::new(&shared, "a", true).mode() == Mode::Notch);
    assert_eq!(screen.text("edge"), "left");
    assert_eq!(screen.layout()["style"]["width"], 600);
    let own = view(
        json!({"mode": "simple", "offset": "far", "simpleSize": 30}),
        json!({"hud": {}}),
    );
    let screen = Screen::new(&own, "a", true);
    assert!(screen.mode() == Mode::Simple);
    // A value of the wrong type falls back to the default.
    assert_eq!(screen.number("offset"), 0.5);
    assert_eq!(screen.number("simpleSize"), 30.0);
    assert_eq!(screen.layout(), &json!({"hud": {}}));
    // A screen saved in the retired Dynamic mode draws as Simple.
    let dynamic = view(json!({"mode": "logos", "edge": "left"}), json!({}));
    let screen = Screen::new(&dynamic, "a", true);
    assert!(screen.mode() == Mode::Simple);
    assert_eq!(screen.mode_name(), "simple");
    assert_eq!(screen.text("edge"), "left");
}

#[test]
fn a_strip_is_as_wide_as_geometry_ts_draws_it() {
    let defaults = view(json!({}), json!({}));
    let screen = Screen::new(&defaults, "a", false);
    let labels = |n: usize| vec!["72%".to_owned(); n];
    assert_eq!(
        strip_width(&screen, Mode::Notch, Edge::Top, &labels(3), 185.0),
        185.0
    );
    assert_eq!(
        strip_width(&screen, Mode::Simple, Edge::Top, &[], 0.0),
        32.0
    );
    // Simple, 22 pt with rings and numbers: 5 + 3 × (22 + 5 + 21) + 2 × 10 + 10,
    // or a column as wide as its widest row and 3 pt of margin.
    assert_eq!(
        strip_width(&screen, Mode::Simple, Edge::Top, &labels(3), 0.0),
        179.0
    );
    assert_eq!(
        strip_width(&screen, Mode::Simple, Edge::Right, &labels(3), 0.0),
        66.0
    );
}

#[test]
fn a_screen_reads_its_own_hide_switch() {
    let view = view(json!({"hidden": true}), json!({}));
    assert!(Screen::new(&view, "a", false).flag("hidden"));
    assert!(!Screen::new(&view, "b", false).flag("hidden"));
}

#[test]
fn shortest_window_first_counts_only_on_a_simple_dock_with_numbers() {
    let on = |own: Value, has_notch: bool| {
        let view = view(own, json!({}));
        Screen::new(&view, "a", has_notch).shortest_window_first()
    };
    // The defaults draw segments with numbers beside them.
    assert!(on(
        json!({"mode": "simple", "shortestWindowFirst": true}),
        false
    ));
    assert!(!on(json!({"mode": "simple"}), false));
    // A Notch writes no numbers, and a dock without them has none to move.
    assert!(!on(
        json!({"mode": "notch", "shortestWindowFirst": true}),
        true
    ));
    assert!(!on(json!({"shortestWindowFirst": true}), true));
    assert!(!on(
        json!({"mode": "simple", "showsNumbers": false, "shortestWindowFirst": true}),
        false
    ));
    assert!(on(
        json!({"mode": "simple", "simpleStyle": "numbers", "showsNumbers": false,
            "shortestWindowFirst": true}),
        false
    ));
}

#[test]
fn unchanged_plan_detects_os_move_resize_or_hidden_window_after_unlock() {
    let saved = super::super::Rect {
        x: -940,
        y: 143,
        width: 752,
        height: 864,
    };
    assert!(placement_matches(true, true, saved, Some(saved)));
    assert!(!placement_matches(
        true,
        true,
        saved,
        Some(super::super::Rect { x: 0, ..saved })
    ));
    assert!(!placement_matches(
        true,
        true,
        saved,
        Some(super::super::Rect {
            width: 940,
            ..saved
        })
    ));
    assert!(!placement_matches(true, false, saved, Some(saved)));
    assert!(!placement_matches(true, true, saved, None));
    assert!(placement_matches(false, false, saved, None));
    assert!(!placement_matches(false, true, saved, Some(saved)));
}

fn monitor(id: &str, x: i32, y: i32, width: u32, height: u32, primary: bool) -> HudMonitor {
    let bounds = super::super::Rect {
        x,
        y,
        width,
        height,
    };
    HudMonitor {
        screen_id: id.into(),
        window_label: id.into(),
        index: 0,
        runtime_id: id.into(),
        persistent_id: None,
        name: None,
        primary,
        bounds,
        work_area: bounds,
        scale_factor: 1.0,
        notch: None,
        notch_coordinate_space: "global-logical-top-left",
    }
}

#[test]
fn manual_display_choice_is_single_and_falls_back_when_unplugged() {
    let monitors = [
        monitor("main", 0, 0, 1920, 1080, true),
        monitor("left", -2560, 0, 2560, 1440, false),
    ];
    let mut settings = json!({"hudScreenId":"left","hudPrimaryOnly":true});
    assert_eq!(selected_screen(monitors.iter(), &settings), Some("left"));
    let selected = selected_screen(monitors.iter(), &settings);
    assert_eq!(
        monitors
            .iter()
            .filter(|monitor| display_visible(monitor, &settings, selected))
            .count(),
        1
    );
    assert_eq!(
        selected_screen(monitors[..1].iter(), &settings),
        Some("main")
    );
    settings["hudScreenId"] = json!("main");
    assert_eq!(selected_screen(monitors.iter(), &settings), Some("main"));
    settings["hudVisible"] = json!(false);
    assert!(monitors
        .iter()
        .all(|monitor| !display_visible(monitor, &settings, Some("main"))));
    settings["hudScreenId"] = json!("");
    assert_eq!(selected_screen(monitors.iter(), &settings), None);
    settings["hudScreenId"] = json!("missing");
    assert_eq!(
        selected_screen(monitors[1..].iter(), &settings),
        Some("left")
    );
    assert_eq!(selected_screen(std::iter::empty(), &settings), None);
}
