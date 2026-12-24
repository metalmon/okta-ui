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
/// в `DESIGN.md`, разделы «Colors»: порог и все числа запаса названы там).
/// Тёмная принимается тем же порогом, не на глаз.
const FLOOR: f64 = 4.5;

/// Порог ПОДСКАЗКИ в пустом поле — ниже общего, и это названо, а не
/// умолчано.
///
/// Подсказка не содержимое: она исчезает при первом нажатии клавиши, по ней
/// не работают и её не перечитывают. Держать её на пороге читаемости —
/// требовать, чтобы она выглядела набранным значением; ровно это владелец и
/// увидел 25.12.2026, дважды сказав, что подсказка от значения неотличима.
///
/// Общий порог при этом не ослаблен ни для чего другого: `muted.foreground`
/// в ящике отдан ТОЛЬКО подсказке (её красит сам набор, перенаправить
/// нечем), а второстепенный текст взял свою меру — `theme::caption`.
const HINT_FLOOR: f64 = 3.0;

/// Пары «надпись на сплошном блоке», обе половины: там, где подложка — сама
/// роль состояния, а надпись — её `foreground`.
const PAIRS: [(&str, &str); 6] = [
    ("accent.foreground", "accent.background"),
    ("primary.foreground", "primary.background"),
    ("success.foreground", "success.background"),
    ("warning.foreground", "warning.background"),
    ("danger.foreground", "danger.background"),
    ("info.foreground", "info.background"),
];

/// Подложки, на которых стоит ОРГАН, а не сплошной блок состояния.
///
/// Чип (`src/chip.rs`) не красит подложку под отметку: он берёт `success`,
/// `warning`, `danger`, `info` **чернилами** поверх того, что под ним.
/// Под ним бывает ровно три вещи: подложка окна, подложка карточки
/// (`group_box` — роль под карточку, см. `src/theme.rs`) и подложка
/// выбранной или наведённой строки (`accent`).
const GROUNDS: [&str; 3] = ["background", "group_box.background", "accent.background"];

/// Ступени текста — роли, которыми рисуют сам текст, а не заливку.
///
/// `DESIGN.md` обещает три: `fg`, `muted-fg` и приглушённую подпись `dim`.
/// Третьей в файле темы нет — ни ключа в `theme/okta.json`, ни поля в
/// `ThemeConfigColors` для неё не заведено, — так что мерим те две, что
/// реально существуют.
const TEXT_STEPS: [&str; 2] = ["foreground", "muted.foreground"];

/// Пять подложек, которые `DESIGN.md` обещает для ступеней текста: окно,
/// карточка (`group_box`), панель (`popover`), приглушённая (`muted`) и
/// подложка выбранного (`accent`). Отдельно от `GROUNDS` ниже: там подложек
/// под чип ровно три, здесь — все пять из обещания.
const TEXT_GROUNDS: [&str; 5] = [
    "background",
    "group_box.background",
    "popover.background",
    "muted.background",
    "accent.background",
];

/// Чернила состояний. Самая тесная пара ящика нашлась именно здесь — `ok` на
/// подложке выбранного, — и до 22.12.2026 ни одна проба её не мерила: пары
/// выше сверяют надпись на сплошном блоке, а это другая пара.
const INKS: [&str; 4] = [
    "success.background",
    "warning.background",
    "danger.background",
    "info.background",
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
/// файла: опечатка в ключе JSON serde тихо отбрасывается, и строка с той
/// же строкой такую опечатку не ловит (как в `tests/theme_file.rs`).
fn role<'a>(colors: &'a ThemeConfigColors, name: &str) -> &'a str {
    let value = match name {
        "foreground" => &colors.foreground,
        "background" => &colors.background,
        "group_box.background" => &colors.group_box,
        "info.foreground" => &colors.info_foreground,
        "info.background" => &colors.info,
        "popover.background" => &colors.popover,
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
    let mut check = |theme_name: &str, fg_name: &str, bg_name: &str, colors| {
        let fg = role(colors, fg_name);
        let bg = role(colors, bg_name);
        let ratio = contrast(fg, bg);
        let floor = if fg_name == "muted.foreground" {
            HINT_FLOOR
        } else {
            FLOOR
        };
        if ratio < floor {
            failures.push(format!(
                "{theme_name}: {fg_name} ({fg}) на {bg_name} ({bg}) — {ratio:.4}:1, порог {floor}:1"
            ));
        }
    };

    for theme in &set.themes {
        for (fg_name, bg_name) in PAIRS {
            check(&theme.name, fg_name, bg_name, &theme.colors);
        }
        // Ступени текста — на всех пяти подложках, которые обещает DESIGN.md,
        // не на тех трёх, что были видны прежде.
        for step in TEXT_STEPS {
            for ground in TEXT_GROUNDS {
                check(&theme.name, step, ground, &theme.colors);
            }
        }
        // Чернила состояния на подложке органа — та самая пара, которой проба
        // не видела, пока мерила только сплошной блок.
        for ink in INKS {
            for ground in GROUNDS {
                check(&theme.name, ink, ground, &theme.colors);
            }
        }
    }

    assert!(failures.is_empty(), "контраст ниже порога:\n{}", failures.join("\n"));
}
