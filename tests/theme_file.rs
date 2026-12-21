//! Вид ящика — файл темы, а не тело `install`.
//!
//! Проверяется форма (`ThemeSet`, обе половины) и число (светлая половина —
//! ровно та палитра, что раньше тыкал код построчно): разойдётся файл с
//! числами из `theme.rs`, проба скажет, какая роль. Тёмная половина здесь —
//! заготовка со светлыми числами (задача 4 пишет её палитру), поэтому она
//! проверяется наравне со светлой только на форму, не на числа.

use gpui_component::ThemeSet;

const THEME_JSON: &str = include_str!("../theme/okta.json");

/// Файл несёт ровно две половины, и в каждой объявлены гарнитура и кегль.
#[test]
fn the_file_carries_one_light_and_one_dark_half() {
    let set: ThemeSet = serde_json::from_str(THEME_JSON).unwrap();
    let modes: Vec<(String, bool)> = set
        .themes
        .iter()
        .map(|t| (t.name.to_string(), t.mode.is_dark()))
        .collect();
    assert_eq!(modes.len(), 2, "половин должно быть ровно две: {modes:?}");
    assert_eq!(
        modes.iter().filter(|(_, dark)| *dark).count(),
        1,
        "тёмная половина должна быть ровно одна: {modes:?}"
    );
    assert_eq!(
        modes.iter().filter(|(_, dark)| !*dark).count(),
        1,
        "светлая половина должна быть ровно одна: {modes:?}"
    );
    for t in &set.themes {
        assert!(
            t.font_family.is_some() && t.font_size.is_some(),
            "{}: гарнитура и кегль обязаны быть объявлены",
            t.name
        );
    }
}

/// Вид светлой половины — ТОТ ЖЕ, что был в коде. Числа взяты из `theme.rs`
/// и стоят здесь значениями: разойдётся файл с ними — проба скажет, какая роль.
#[test]
fn the_light_half_is_the_colours_the_code_used_to_poke() {
    let set: ThemeSet = serde_json::from_str(THEME_JSON).unwrap();
    let light = set
        .themes
        .iter()
        .find(|t| !t.mode.is_dark())
        .expect("светлая половина обязана быть в файле");

    assert_eq!(light.font_family.as_deref(), Some("Golos Text"));
    assert_eq!(light.font_size, Some(14.));
    assert_eq!(light.mono_font_family.as_deref(), Some("JetBrains Mono"));
    assert_eq!(light.mono_font_size, Some(12.5));
    assert_eq!(light.radius, Some(4));
    assert_eq!(light.radius_lg, Some(8));

    let c = &light.colors;
    let hex = |v: &Option<gpui::SharedString>| v.as_deref().unwrap().to_ascii_uppercase();

    assert_eq!(hex(&c.background), "#F5F2EE");
    assert_eq!(hex(&c.foreground), "#262120");
    assert_eq!(hex(&c.muted), "#F0EDE6");
    assert_eq!(hex(&c.muted_foreground), "#655E56");
    assert_eq!(hex(&c.accent), "#EEEBE6");
    assert_eq!(hex(&c.border), "#E5DFD5");
    assert_eq!(hex(&c.sidebar), "#FEFDFB");
    assert_eq!(hex(&c.popover), "#FEFDFB");
    assert_eq!(hex(&c.title_bar), "#F5F2EE");
    assert_eq!(hex(&c.title_bar_border), "#F5F2EE");
    assert_eq!(hex(&c.success), "#237A3F");
    assert_eq!(hex(&c.warning), "#8F6210");
    assert_eq!(hex(&c.danger), "#8F2F2F");
    assert_eq!(hex(&c.info), "#8A5A00");
    assert_eq!(hex(&c.ring), "#393530");
    assert_eq!(hex(&c.primary), "#393530");
    assert_eq!(hex(&c.list), "#FEFDFB");
    assert_eq!(hex(&c.list_hover), "#EEEBE6");
    assert_eq!(hex(&c.list_active), "#EEEBE6");
    assert_eq!(hex(&c.list_active_border), "#E5DFD5");
}

/// Каждая названная роль есть в ОБЕИХ половинах: у загрузчика на пропущенный
/// цвет запасной (`apply_color!(fallback = …)`), и окно поедет на чужом
/// умолчании молча (на что смотреть ревьюеру, 1).
#[test]
fn every_named_role_is_set_in_both_halves() {
    let v: serde_json::Value = serde_json::from_str(THEME_JSON).unwrap();
    const ROLES: &[&str] = &[
        "background",
        "foreground",
        "border",
        "input.border",
        "ring",
        "caret",
        "selection.background",
        "muted.background",
        "muted.foreground",
        "accent.background",
        "accent.foreground",
        "secondary.background",
        "secondary.hover.background",
        "secondary.active.background",
        "secondary.foreground",
        "primary.background",
        "primary.hover.background",
        "primary.active.background",
        "primary.foreground",
        "success.background",
        "success.foreground",
        "success.hover.background",
        "success.active.background",
        "danger.background",
        "danger.foreground",
        "danger.hover.background",
        "danger.active.background",
        "warning.background",
        "warning.foreground",
        "warning.hover.background",
        "warning.active.background",
        "info.background",
        "info.foreground",
        "info.hover.background",
        "info.active.background",
        "link",
        "link.hover",
        "link.active",
        "popover.background",
        "popover.foreground",
        "list.background",
        "list.active.background",
        "list.active.border",
        "list.even.background",
        "list.hover.background",
        "tab_bar.background",
        "tab_bar.segmented.background",
        "tab.background",
        "tab.foreground",
        "tab.active.background",
        "tab.active.foreground",
        "title_bar.background",
        "title_bar.border",
        "status_bar.background",
        "status_bar.border",
        "sidebar.background",
        "sidebar.border",
        "sidebar.foreground",
        "sidebar.accent.background",
        "sidebar.accent.foreground",
        "scrollbar.background",
        "scrollbar.thumb.background",
        "scrollbar.thumb.hover.background",
        "switch.background",
        "switch.thumb.background",
        "group_box.background",
        "group_box.foreground",
        "skeleton.background",
        "slider.background",
        "slider.thumb.background",
        "progress.bar.background",
        "description_list.label.background",
        "description_list.label.foreground",
        "accordion.background",
        "drag.border",
        "drop_target.background",
        "window.border",
    ];

    let mut missing = Vec::new();
    for theme in v["themes"].as_array().unwrap() {
        let name = theme["name"].as_str().unwrap();
        let colors = &theme["colors"];
        for role in ROLES {
            if colors.get(role).and_then(|v| v.as_str()).is_none() {
                missing.push(format!("{name}: {role}"));
            }
        }
    }
    assert!(missing.is_empty(), "роль не задана в половине: {missing:?}");
}
