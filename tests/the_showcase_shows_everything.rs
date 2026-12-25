//! Непоказанного органа не существует.
//!
//! Это первое правило образца, и оно у нас уже один раз провалилось: поля с
//! подписью в ящике не было, окно 1c-connect собрало форму само, и каждый,
//! кто смотрел на витрину как на образец, переписывал её частные `label` и
//! `field` у себя. Органа, которого не видно на витрине, не найдут — его
//! напишут заново.
//!
//! Сторож поэтому следит не за видом, а за ПОЛНОТОЙ: всякий вывезенный орган
//! зван витриной хотя бы раз.
//!
//! **Почему перечень здесь, а не выведен из `lib.rs`.** Наружу выходят не
//! только органы: есть меры (`Mark`, `Stage`), роды (`Pick`, `Edge`), числа
//! раскладки (`RAIL`, `FLOOR`) и чужой переизлучённый тип. Выводить органы
//! из экспорта пришлось бы отсевом по списку исключений — а список исключений
//! ровно так же надо вести руками, только ошибка в нём тише: забытый орган
//! молча уедет в «не орган». Поэтому перечни оба явные, и второй сторож
//! следит, чтобы вывезенное имя попало ровно в один из них.

/// Органы: то, что рисует, и что витрина обязана показать.
const ORGANS: &[&str] = &[
    "Ask", "Blank", "Block", "Button", "Card", "Chip", "Chrome", "Code", "Dialog", "Field", "Find",
    "Flow", "IconButton", "Key", "Leaf", "LogLine", "Menu", "Notice", "Panel", "Rail", "Row",
    "Pace", "Rows", "Scroll", "Sel", "Share", "Shell", "Sign", "Srv", "Step", "Tabs", "Toggle",
    "Who",
];

/// Вывезенное, что органом не является: меры, роды, числа, чужие типы.
///
/// Показывать их витрине незачем — они показываются ВМЕСТЕ с органом,
/// которому принадлежат.
const NOT_ORGANS: &[&str] = &[
    "ButtonKind",
    "Computer",
    "Edge",
    "FLOOR",
    "FOOT_HEIGHT",
    "GUTTER",
    "Handler",
    "KeyAnswer",
    "Kind",
    "Layout",
    "MIN_WINDOW",
    "Mark",
    "PanelMode",
    "Pick",
    "RAIL",
    "RAIL_MIN",
    "RailItem",
    "Side",
    "Stage",
    "ThemeMode",
    "Toward",
    "layout",
    "layout_with",
    "min_window",
    "rail_fits",
];

fn read(file: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file)).unwrap()
}

/// Имена, вывезенные из `lib.rs`: всё, что стоит в `pub use` и `pub type`.
fn exported() -> Vec<String> {
    let src = read("src/lib.rs");
    let mut out = Vec::new();
    for line in src.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("pub type ") {
            if let Some(name) = rest.split(['=', '<', ' ']).next() {
                out.push(name.trim().to_string());
            }
            continue;
        }
        if !line.starts_with("pub use ") && !line.starts_with("pub mod ") {
            // Продолжение многострочного `pub use`: имена через запятую.
            if out.is_empty() || !line.ends_with(',') {
                continue;
            }
        }
        for part in line
            .trim_start_matches("pub use ")
            .trim_end_matches(';')
            .split(['{', '}', ',', ';'])
        {
            let name = part.trim().rsplit("::").next().unwrap_or("").trim();
            if !name.is_empty()
                && name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_')
                && name != "pub"
                && name != "mod"
            {
                out.push(name.to_string());
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

#[test]
fn every_organ_is_shown_by_the_showcase() {
    let gallery = read("examples/gallery.rs");
    let missing: Vec<_> = ORGANS
        .iter()
        .filter(|organ| !gallery.contains(&format!("{organ}::")))
        .collect();
    assert!(
        missing.is_empty(),
        "витрина не показывает органы {missing:?} — их не найдут и напишут заново, как уже случилось с полем"
    );
}

/// Вывезенное имя названо либо органом, либо не-органом, но не ни тем ни
/// другим: иначе новый орган уехал бы мимо сторожа молча.
#[test]
fn every_exported_name_is_classified() {
    // Модули (`pub mod ask`) сюда попадают именем модуля — их носитель
    // назван типом внутри, и классифицируется он, а не модуль.
    let modules = ["ask", "dialog", "tabs", "theme"];
    let exported = exported();
    assert!(
        exported.len() > 30,
        "из `lib.rs` вычитано всего {} имён — разбор сломался, и сторож сторожит пустоту",
        exported.len()
    );
    let unclassified: Vec<_> = exported
        .into_iter()
        .filter(|name| {
            !ORGANS.contains(&name.as_str())
                && !NOT_ORGANS.contains(&name.as_str())
                && !modules.contains(&name.as_str())
        })
        .collect();
    assert!(
        unclassified.is_empty(),
        "вывезено, но не названо ни органом, ни не-органом: {unclassified:?}. Орган — в ORGANS (и тогда витрина обязана его показать), мера или число — в NOT_ORGANS"
    );
}
