//! Метка фокуса горит от клавиатуры, а не от мыши.
//!
//! **Беда, из-за которой сторож написан.** Органы красили фокус через
//! `.focus(…)` — он горит, пока элемент сфокусирован, чем бы фокус ни был
//! взят. В GPUI щелчок по месту, которое фокус не берёт, предыдущий фокус НЕ
//! снимает: нажав бутерброд вкладок, человек получал рамку, которая не
//! сходила, куда бы он дальше ни тыкал. Нашёл владелец 25.12.2026 словами
//! «с меню гамбургера фокус не сходит».
//!
//! **Правило.** Метка фокуса — для того, кто ходит клавишами: ему нужно
//! видеть, где он. Щёлкнувший мышью и так знает, куда попал, и метка ему
//! только мешает. В GPUI это `focus_visible` — «сфокусирован И последний ввод
//! был с клавиатуры».
//!
//! **Исключение одно и оно не здесь:** подчёркивание поля ввода
//! ([`okta_ui::Field`]) говорит «каретка тут», а каретка настоящая при любом
//! способе входа в поле. Оно и не красится через `.focus(…)` — поле
//! спрашивает `is_focused` само.

fn sources() -> Vec<(String, String)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    std::fs::read_dir(dir)
        .unwrap()
        .filter_map(|entry| {
            let name = entry.unwrap().file_name().to_string_lossy().into_owned();
            name.ends_with(".rs").then(|| {
                let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("src")
                    .join(&name);
                let text = std::fs::read_to_string(path)
                    .unwrap()
                    .lines()
                    .filter(|line| !line.trim_start().starts_with("//"))
                    .collect::<Vec<_>>()
                    .join("\n");
                (name, text)
            })
        })
        .collect()
}

#[test]
fn no_organ_paints_focus_from_a_mouse_click() {
    let guilty: Vec<_> = sources()
        .into_iter()
        .filter(|(_, text)| text.contains(".focus(|"))
        .map(|(name, _)| name)
        .collect();
    assert!(
        guilty.is_empty(),
        "органы красят фокус через `.focus(…)`: {guilty:?}. Метка загорится от мышиного щелчка и не сойдёт, пока фокус не заберёт кто-то другой. Нужен `focus_visible`"
    );
}

/// Сторож стережёт не пустоту: метка фокуса в ящике вообще есть.
#[test]
fn the_box_does_mark_the_keyboard_focus() {
    let marks = sources()
        .into_iter()
        .filter(|(_, text)| text.contains(".focus_visible(|"))
        .count();
    assert!(
        marks >= 5,
        "меток фокуса нашлось всего {marks} — либо разбор сломался, либо ходить по ящику клавишами стало некуда"
    );
}
