//! Орган не знает цвета числом: цвет приходит от темы, иначе тёмная половина
//! окажется наполовину светлой (на что смотреть ревьюеру, 4).
//!
//! **Сторожит ровно то, чего не видит компилятор.** До 22.12.2026 здесь лежал
//! перечень из девятнадцати имён вида `theme::CARD` — снятых констант и
//! помощников. Ни одно из них в `theme.rs` уже не объявлено, а значит их
//! возврат ловит сборка, и ловит лучше: по имени, строкой и сразу. Перечень
//! был обещанием, которое давно исполнял кто-то другой.
//!
//! Настоящий риск другой и перечнем имён не ловился вовсе: **цветовой литерал
//! прямо в органе** — `rgb(0xfaf8f5)`, `hsla(…)`. Такой орган берёт светлое
//! число и несёт его в тёмную половину молча: ни сборка, ни проба контраста,
//! ни проба файла темы про него не знают — файл темы он не читает.
//!
//! Обходит `src/` и `examples/`. Витрина входит нарочно: она тоже уезжает в
//! открытый репозиторий и тоже показывает, КАК берут ящик. Из обхода изъят
//! один `theme.rs`: его `#[cfg(test)]`-помощник `c(hex)` переводит число в
//! `Hsla` затем, чтобы сверить положенное `install`-ом с ожидаемым, — это
//! проба палитры, а не орган, красящий себя числом.

use std::path::Path;

/// Способы назвать цвет числом. Орган обязан звать `cx.theme()`, а не их.
const FORBIDDEN: [&str; 4] = ["rgb(0x", "rgba(0x", "hsla(", "rgb(0X"];

#[test]
fn no_organ_names_a_colour_by_number() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut guilty = Vec::new();
    let mut read = Vec::new();

    let mut check = |path: &Path| {
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            return;
        }
        if path.file_name().and_then(|n| n.to_str()) == Some("theme.rs") {
            return;
        }
        let Ok(text) = std::fs::read_to_string(path) else {
            return;
        };
        read.push(path.to_path_buf());
        for word in FORBIDDEN {
            if text.contains(word) {
                guilty.push(format!("{}: {word}", path.display()));
            }
        }
    };

    for dir in ["src", "examples"] {
        walk(&root.join(dir), &mut check);
    }

    // Пустой обход молчит так же, как чистое дерево: охват тоже проба.
    assert!(
        read.len() >= 15,
        "сторож прочитал всего {} файлов — охват потерян",
        read.len()
    );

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
