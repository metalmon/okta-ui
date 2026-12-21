//! Наша площадка в ящике не упоминается НИГДЕ, включая примеры.
//!
//! Обходит `src/` и `examples/` целиком, а не названный файл: новый пример
//! со свежими адресами обязан падать так же, как старый.
//!
//! Каталог `tests/` в обход не входит нарочно: иначе проба читает
//! собственный перечень запрещённых слов и падает на себе же. Проб тут
//! немного и они лежат отдельными файлами, а не модулем внутри src/ — так
//! что исключить их проще, не читая `tests/` вовсе.

use std::path::Path;

#[test]
fn neither_sources_nor_examples_name_our_hosts() {
    const FORBIDDEN: [&str; 8] = [
        "oktaplus",
        "okta.local",
        "keytab",
        "voltd",
        "volt-01",
        "volt-backend",
        "volt-index",
        "volt-setup",
    ];

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut guilty = Vec::new();

    for dir in ["src", "examples"] {
        walk(&root.join(dir), &mut |path| {
            let Ok(text) = std::fs::read_to_string(path) else {
                return;
            };
            let lower = text.to_lowercase();
            for word in FORBIDDEN {
                if lower.contains(word) {
                    guilty.push(format!("{}: {word}", path.display()));
                }
            }
        });
    }

    assert!(guilty.is_empty(), "наша оснастка в ящике: {guilty:?}");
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
