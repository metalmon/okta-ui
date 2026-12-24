//! Вид ящика — файл темы, а не тело `install`.
//!
//! Проверяется форма — `ThemeSet`, обе половины: каждая названная роль задана
//! в КАЖДОЙ из них, иначе окно поедет на чужом умолчании молча.
//!
//! Числом проверяется только светлая половина, и не затем, что тёмная хуже:
//! светлая — та палитра, что раньше тыкал код построчно, и проба сторожит
//! переезд, а не сам вид. Вид обеих половин сторожат замером
//! `tests/contrast.rs` и власть `DESIGN.md`.

use gpui_component::ThemeSet;
use okta_ui::theme::{DARK, LIGHT};

const THEME_JSON: &str = include_str!("../theme/okta.json");

/// Обе половины находятся ПО ИМЕНИ, а не по порядку.
///
/// `install` берёт их индексацией карты: `reg.themes()[LIGHT]`. Переименуют
/// половину в `theme/okta.json` — и все пробы на форму, число и контраст
/// останутся зелёными (им имя безразлично, они ходят по `set.themes`), а
/// чужое приложение упадёт паникой на первой же строке своего старта.
/// Две меры одного имени — константа ящика и ключ файла — сводятся здесь, и
/// больше нигде.
#[test]
fn both_halves_are_found_by_the_names_install_asks_for() {
    let set: ThemeSet = serde_json::from_str(THEME_JSON).unwrap();
    let names: Vec<&str> = set.themes.iter().map(|t| t.name.as_ref()).collect();

    for wanted in [LIGHT, DARK] {
        assert!(
            names.contains(&wanted),
            "`install` ищет половину по имени {wanted:?}, а в файле {names:?}"
        );
    }
}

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
    // Подсказка в пустом поле, а не второстепенный текст: с 25.12.2026
    // `muted.foreground` отдан ЕЙ одной и осветлён, чтобы она не читалась
    // набранным значением (владелец сказал это дважды, глядя на витрину).
    // Второстепенный текст взял свою меру — `theme::caption`. Порог для
    // подсказки тоже свой и назван в `contrast.rs`.
    assert_eq!(hex(&c.muted_foreground), "#8A8278");
    assert_eq!(hex(&c.accent), "#EEEBE6");
    assert_eq!(hex(&c.border), "#E5DFD5");
    assert_eq!(hex(&c.sidebar), "#FEFDFB");
    assert_eq!(hex(&c.popover), "#FEFDFB");
    assert_eq!(hex(&c.title_bar), "#F5F2EE");
    assert_eq!(hex(&c.title_bar_border), "#F5F2EE");
    // `ok` и `warn` притемнены 22.12.2026 на 0,4 пункта светлоты: на подложке
    // ВЫБРАННОГО прежние `#237A3F` и `#8F6210` давали 4,4974 и 4,5026, то есть
    // ниже порога и ровно на черте. Довод и замер — в `DESIGN.md`, а красит
    // эту пару `tests/contrast.rs`.
    assert_eq!(hex(&c.success), "#23783E");
    assert_eq!(hex(&c.warning), "#8D6010");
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
///
/// Сверка — по полю разобранной `ThemeConfigColors`, а не по строке ключа
/// из текста JSON: опечатка в ключе файла (скажем, `slider.bar.background`
/// вместо `slider.background`) serde тихо отбрасывается как незнакомое
/// поле, а настоящее поле (`slider_bar`) остаётся `None` — сверка строки с
/// той же строкой такую опечатку не поймает никогда, а сверка по полю
/// красит пробу красным.
#[test]
fn every_named_role_is_set_in_both_halves() {
    let set: ThemeSet = serde_json::from_str(THEME_JSON).unwrap();

    let mut missing = Vec::new();
    for theme in &set.themes {
        let c = &theme.colors;
        let roles: [(&str, bool); 78] = [
            ("background", c.background.is_some()),
            ("foreground", c.foreground.is_some()),
            ("border", c.border.is_some()),
            ("input.border", c.input.is_some()),
            ("ring", c.ring.is_some()),
            ("caret", c.caret.is_some()),
            ("selection.background", c.selection.is_some()),
            ("muted.background", c.muted.is_some()),
            ("muted.foreground", c.muted_foreground.is_some()),
            ("accent.background", c.accent.is_some()),
            ("accent.foreground", c.accent_foreground.is_some()),
            ("secondary.background", c.secondary.is_some()),
            ("secondary.hover.background", c.secondary_hover.is_some()),
            ("secondary.active.background", c.secondary_active.is_some()),
            ("secondary.foreground", c.secondary_foreground.is_some()),
            ("primary.background", c.primary.is_some()),
            ("primary.hover.background", c.primary_hover.is_some()),
            ("primary.active.background", c.primary_active.is_some()),
            ("primary.foreground", c.primary_foreground.is_some()),
            ("success.background", c.success.is_some()),
            ("success.foreground", c.success_foreground.is_some()),
            ("success.hover.background", c.success_hover.is_some()),
            ("success.active.background", c.success_active.is_some()),
            ("danger.background", c.danger.is_some()),
            ("danger.foreground", c.danger_foreground.is_some()),
            ("danger.hover.background", c.danger_hover.is_some()),
            ("danger.active.background", c.danger_active.is_some()),
            ("warning.background", c.warning.is_some()),
            ("warning.foreground", c.warning_foreground.is_some()),
            ("warning.hover.background", c.warning_hover.is_some()),
            ("warning.active.background", c.warning_active.is_some()),
            ("info.background", c.info.is_some()),
            ("info.foreground", c.info_foreground.is_some()),
            ("info.hover.background", c.info_hover.is_some()),
            ("info.active.background", c.info_active.is_some()),
            ("link", c.link.is_some()),
            ("link.hover", c.link_hover.is_some()),
            ("link.active", c.link_active.is_some()),
            ("popover.background", c.popover.is_some()),
            ("popover.foreground", c.popover_foreground.is_some()),
            ("list.background", c.list.is_some()),
            ("list.active.background", c.list_active.is_some()),
            ("list.active.border", c.list_active_border.is_some()),
            ("list.even.background", c.list_even.is_some()),
            ("list.hover.background", c.list_hover.is_some()),
            ("tab_bar.background", c.tab_bar.is_some()),
            ("tab_bar.segmented.background", c.tab_bar_segmented.is_some()),
            ("tab.background", c.tab.is_some()),
            ("tab.foreground", c.tab_foreground.is_some()),
            ("tab.active.background", c.tab_active.is_some()),
            ("tab.active.foreground", c.tab_active_foreground.is_some()),
            ("title_bar.background", c.title_bar.is_some()),
            ("title_bar.border", c.title_bar_border.is_some()),
            ("status_bar.background", c.status_bar.is_some()),
            ("status_bar.border", c.status_bar_border.is_some()),
            ("sidebar.background", c.sidebar.is_some()),
            ("sidebar.border", c.sidebar_border.is_some()),
            ("sidebar.foreground", c.sidebar_foreground.is_some()),
            ("sidebar.accent.background", c.sidebar_accent.is_some()),
            (
                "sidebar.accent.foreground",
                c.sidebar_accent_foreground.is_some(),
            ),
            ("scrollbar.background", c.scrollbar.is_some()),
            ("scrollbar.thumb.background", c.scrollbar_thumb.is_some()),
            (
                "scrollbar.thumb.hover.background",
                c.scrollbar_thumb_hover.is_some(),
            ),
            ("switch.background", c.switch.is_some()),
            ("switch.thumb.background", c.switch_thumb.is_some()),
            ("group_box.background", c.group_box.is_some()),
            ("group_box.foreground", c.group_box_foreground.is_some()),
            ("skeleton.background", c.skeleton.is_some()),
            ("slider.background", c.slider_bar.is_some()),
            ("slider.thumb.background", c.slider_thumb.is_some()),
            ("progress.bar.background", c.progress_bar.is_some()),
            (
                "description_list.label.background",
                c.description_list_label.is_some(),
            ),
            (
                "description_list.label.foreground",
                c.description_list_label_foreground.is_some(),
            ),
            ("accordion.background", c.accordion.is_some()),
            ("drag.border", c.drag_border.is_some()),
            ("drop_target.background", c.drop_target.is_some()),
            ("window.border", c.window_border.is_some()),
            ("overlay", c.overlay.is_some()),
        ];
        for (role, present) in roles {
            if !present {
                missing.push(format!("{}: {role}", theme.name));
            }
        }
    }
    assert!(missing.is_empty(), "роль не задана в половине: {missing:?}");
}
