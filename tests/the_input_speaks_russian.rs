//! У поля ввода меню по правой кнопке говорит по-русски.
//!
//! Слова этого меню даёт набор, и русского среди его языков нет (en, zh-CN,
//! zh-HK, zh-TW, it); подложить язык снаружи тоже нельзя — переводы вшиты в
//! набор при его сборке. Единственная дверь — `Input::context_menu`, и ящик
//! в неё входит (см. `russian_menu` в `src/field.rs`).
//!
//! Сторож читает исходник, потому что прочесть собранное меню нечем: перечень
//! его пунктов набор наружу не отдаёт (`enum NativeMenuItem` не вывезен), и
//! живая проба не смогла бы спросить, что в меню написано.
//!
//! Стережём не один зов, а ПРАВИЛО: всякое поле ввода в ящике входит в эту
//! дверь. Сегодня поле одно; второе, заведённое без неё, заговорит
//! по-английски молча — ровно тот разряд, из-за которого сторож и написан.

fn code_of(file: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file))
        .unwrap()
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn files_building_an_input() -> Vec<String> {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    std::fs::read_dir(src)
        .unwrap()
        .filter_map(|entry| {
            let name = entry.unwrap().file_name().to_string_lossy().into_owned();
            let path = format!("src/{name}");
            code_of(&path).contains("Input::new(").then_some(path)
        })
        .collect()
}

#[test]
fn every_input_in_the_box_gets_the_russian_menu() {
    let found = files_building_an_input();
    assert!(
        !found.is_empty(),
        "в ящике не нашлось ни одного поля ввода — сторож стережёт пустоту"
    );
    for file in found {
        assert!(
            code_of(&file).contains(".context_menu("),
            "{file}: поле ввода заведено без `context_menu` — меню по правой кнопке заговорит по-английски словами набора"
        );
    }
}

#[test]
fn the_guard_reads_code_and_not_the_comments() {
    assert!(
        !code_of("src/field.rs").contains("//"),
        "из исходника поля не вычищены пояснения — сторож вылечится упоминанием `context_menu` в комментарии"
    );
}
