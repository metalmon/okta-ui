//! Орган не знает цвета числом: цвет приходит от темы, иначе тёмная половина
//! окажется наполовину светлой (на что смотреть ревьюеру, 4).
//!
//! Читает `src/**/*.rs` кроме самого `theme.rs`, падает на любом упоминании
//! цветовой константы или снятых помощников. Витрина (`examples/`) сюда не
//! входит: `examples/gallery.rs:379` — десятое место, его ловит не сторож, а
//! прямое чтение задания.
//!
//! Перечень — все цветовые константы `theme.rs`, а не те четыре, что
//! нашлись первыми: на этот сторож опирается задача 4, и обещание уже, чем
//! список, подводит её тише, чем отсутствие сторожа вовсе.

use std::path::Path;

#[test]
fn no_organ_names_a_colour_by_number() {
    const FORBIDDEN: [&str; 19] = [
        "theme::card()",
        "theme::ring()",
        "theme::BG",
        "theme::CARD",
        "theme::PANEL",
        "theme::MUTED",
        "theme::ACCENT",
        "theme::FG",
        "theme::MUTED_FG",
        "theme::DIM",
        "theme::LINE",
        "theme::LINE_2",
        "theme::PRIMARY",
        "theme::OK",
        "theme::WARN",
        "theme::BAD",
        "theme::BUSY",
        "theme::STRONG",
        "theme::RING",
    ];

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut guilty = Vec::new();

    walk(&root.join("src"), &mut |path| {
        if path.file_name().and_then(|n| n.to_str()) == Some("theme.rs") {
            return;
        }
        let Ok(text) = std::fs::read_to_string(path) else {
            return;
        };
        for word in FORBIDDEN {
            if text.contains(word) {
                guilty.push(format!("{}: {word}", path.display()));
            }
        }
    });

    assert!(guilty.is_empty(), "орган зовёт цвет числом: {guilty:?}");
}

fn walk(dir: &Path, visit: &mut impl FnMut(&Path)) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            walk(&path, visit);
        } else {
            visit(&path);
        }
    }
}
