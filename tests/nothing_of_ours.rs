//! Наша площадка в ящике не упоминается НИГДЕ, включая примеры и `DESIGN.md`.
//!
//! Перечень — про площадку и учётные записи, и только про них. Имена наших
//! машин, файловых серверов и продуктов в этот перечень **не входят нарочно**:
//! широкое ревью ветки 22.12.2026 нашло их в витрине и в комментарии
//! `theme.rs`, и владелец решил оставить их как есть. Добавить их сюда значит
//! покрасить сторожа красным на том, что решено оставить.
//!
//! Обходит `src/`, `examples/`, `theme/` и `fonts/` целиком, а не названный
//! файл: новый пример со свежими адресами обязан падать так же, как старый.
//! `theme/` и `fonts/` добавлены 22.12.2026: их чистота была объявлена
//! КОММЕНТАРИЕМ, а комментарий ошибается молча — новый файл темы с чужим
//! адресом проскочил бы. Корень ящика — только его собственные файлы, не
//! рекурсивно: `DESIGN.md` переехал сюда (`c2e3d2f`) и уедет вместе с ящиком
//! в открытый репозиторий, а до этой правки сторож его не видел вовсе — путь
//! нашёлся в нём не пробой, а вручную. Следующая такая строка обязана падать
//! сама.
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
        // Домен, а не правообладатель. Голым словом `oktaplus` здесь стоять
        // нельзя: открытый репозиторий под Apache-2.0 ОБЯЗАН называть владельца
        // авторских прав, и `LICENSE` с `NOTICE` законно несут «Copyright 2026
        // OktaPlus». Сторож с голым словом падал на них же — поймал это CI
        // первым же прогоном после публикации, 22.12.2026.
        "oktaplus.ru",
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
    let mut read = Vec::new();

    let mut check = |path: &Path| {
        let Ok(text) = std::fs::read_to_string(path) else {
            // Двоичное (шрифты) — словам неоткуда взяться, но и прочитать его
            // строкой нельзя. Молчаливый пропуск тут и есть ответ.
            return;
        };
        read.push(path.to_path_buf());
        let lower = text.to_lowercase();
        for word in FORBIDDEN {
            if lower.contains(word) {
                guilty.push(format!("{}: {word}", path.display()));
            }
        }
    };

    for dir in ["src", "examples", "theme", "fonts"] {
        walk(&root.join(dir), &mut check);
    }

    // Корень ящика — не рекурсивно: `tests/` держит свой список запрещённых
    // слов и падал бы на себе же. Остальные каталоги обойдены выше.
    if let Ok(entries) = std::fs::read_dir(root) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() {
                check(&path);
            }
        }
    }

    // Зелень сторожа что-то значит только вместе с охватом: пустой обход
    // молчит ровно так же, как чистое дерево. До 22.12.2026 охват `theme/` и
    // `fonts/` был объявлен комментарием — и комментарий ошибся бы молча.
    for must in ["theme", "fonts", "src", "examples"] {
        assert!(
            read.iter().any(|p| p.components().any(|c| c.as_os_str() == must)),
            "сторож не прочитал ни одного текстового файла в {must}/ — охват потерян"
        );
    }
    assert!(
        read.iter().any(|p| p.file_name().and_then(|n| n.to_str()) == Some("DESIGN.md")),
        "сторож не прочитал DESIGN.md — а он уезжает в открытый репозиторий"
    );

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
