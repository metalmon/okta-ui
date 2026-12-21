//! Порог контраста держит обе половины, не на глаз.
//!
//! Формула — WCAG 2.1 относительная яркость (sRGB → линейный,
//! 0,2126/0,7152/0,0722) и отношение `(L1+0,05)/(L2+0,05)`: десять строк,
//! без крейта — он один на ящик, который едет в два приложения.
//!
//! Числа читаются из разобранного файла темы (`ThemeSet`), а не набраны
//! здесь заново: вторая мера палитры — та же беда, что чинили в задаче 3.

use gpui_component::{ThemeConfigColors, ThemeSet};

const THEME_JSON: &str = include_str!("../theme/okta.json");

/// Порог 4,5:1 — тот же, которым выверена светлая половина (замеры записаны
/// в `DESIGN.md`: 4,5:1 на подложках, янтарь приглушён с 1,82:1 до 5,3:1).
/// Тёмная принимается тем же порогом, не на глаз.
const FLOOR: f64 = 4.5;

/// Пары «текст на подложке», обе половины.
const PAIRS: [(&str, &str); 8] = [
    ("foreground", "background"),
    ("muted.foreground", "background"),
    ("muted.foreground", "muted.background"),
    ("accent.foreground", "accent.background"),
    ("primary.foreground", "primary.background"),
    ("success.foreground", "success.background"),
    ("warning.foreground", "warning.background"),
    ("danger.foreground", "danger.background"),
];

fn channel(hex_pair: &str) -> f64 {
    let v = u8::from_str_radix(hex_pair, 16).expect("два hex-знака канала") as f64 / 255.0;
    if v <= 0.04045 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

/// Относительная яркость sRGB-цвета вида `#RRGGBB` по WCAG 2.1.
fn relative_luminance(hex: &str) -> f64 {
    let hex = hex.trim_start_matches('#');
    0.2126 * channel(&hex[0..2]) + 0.7152 * channel(&hex[2..4]) + 0.0722 * channel(&hex[4..6])
}

/// Отношение контраста двух цветов: больший запас сверху, по формуле WCAG.
fn contrast(a: &str, b: &str) -> f64 {
    let (la, lb) = (relative_luminance(a), relative_luminance(b));
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

/// Значение роли из разобранной половины темы — через типы, а не текстом
/// файла: опечатка в ключе JSON серлогом тихо отбрасывается, и строка с той
/// же строкой такую опечатку не ловит (как в `tests/theme_file.rs`).
fn role<'a>(colors: &'a ThemeConfigColors, name: &str) -> &'a str {
    let value = match name {
        "foreground" => &colors.foreground,
        "background" => &colors.background,
        "muted.foreground" => &colors.muted_foreground,
        "muted.background" => &colors.muted,
        "accent.foreground" => &colors.accent_foreground,
        "accent.background" => &colors.accent,
        "primary.foreground" => &colors.primary_foreground,
        "primary.background" => &colors.primary,
        "success.foreground" => &colors.success_foreground,
        "success.background" => &colors.success,
        "warning.foreground" => &colors.warning_foreground,
        "warning.background" => &colors.warning,
        "danger.foreground" => &colors.danger_foreground,
        "danger.background" => &colors.danger,
        other => panic!("проба не знает роли {other}"),
    };
    value.as_deref().unwrap_or_else(|| panic!("роль {name} не задана в половине"))
}

#[test]
fn every_text_on_its_ground_clears_the_floor_in_both_halves() {
    let set: ThemeSet = serde_json::from_str(THEME_JSON).expect("файл темы разобрался");

    let mut failures = Vec::new();
    for theme in &set.themes {
        for (fg_name, bg_name) in PAIRS {
            let fg = role(&theme.colors, fg_name);
            let bg = role(&theme.colors, bg_name);
            let ratio = contrast(fg, bg);
            if ratio < FLOOR {
                failures.push(format!(
                    "{}: {fg_name} ({fg}) на {bg_name} ({bg}) — {ratio:.2}:1, порог {FLOOR}:1",
                    theme.name
                ));
            }
        }
    }

    assert!(failures.is_empty(), "контраст ниже порога:\n{}", failures.join("\n"));
}
