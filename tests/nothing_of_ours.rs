//! Наша площадка в ящике не упоминается НИГДЕ, включая примеры и `DESIGN.md`.
//!
//! Обходит `src/` и `examples/` целиком, а не названный файл: новый пример
//! со свежими адресами обязан падать так же, как старый. Корень ящика —
//! только его собственные файлы, не рекурсивно: `DESIGN.md` переехал сюда
//! (`c2e3d2f`) и уедет вместе с ящиком в открытый репозиторий, а до этой
//! правки сторож его не видел вовсе — путь нашёлся в нём не пробой, а
//! вручную. Следующая такая строка обязана падать сама.
//!
//! Каталог `tests/` в обход не входит нарочно: иначе проба читает
//! собственный перечень запрещённых слов и падает на себе же. Проб тут
//! немного и они лежат отдельными файлами, а не модулем внутри src/ — так
//! что исключить их проще, не читая `tests/` вовсе. Нерекурсивный проход по
//! корню этого не задевает: `tests/` там не файл, а каталог, и в список
//! файлов корня не попадает.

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

    let mut check = |path: &Path| {
        let Ok(text) = std::fs::read_to_string(path) else {
            return;
        };
        let lower = text.to_lowercase();
        for word in FORBIDDEN {
            if lower.contains(word) {
                guilty.push(format!("{}: {word}", path.display()));
            }
        }
    };

    for dir in ["src", "examples"] {
        walk(&root.join(dir), &mut check);
    }

    // Корень ящика — не рекурсивно: `tests/` держит свой список и падал бы
    // на себе же, а `theme/`, `fonts/` до него не касаются ничего из списка.
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                check(&path);
            }
        }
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
