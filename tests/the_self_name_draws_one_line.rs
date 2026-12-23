//! Счёт знаков (`MAX_SAID_NAME_CHARS`, `src/ask.rs`) — второй рубеж, не
//! первый: он не мешает колонке самой разложить длинное самоназвание на
//! НЕСКОЛЬКО видимых строк, перенос по словам включён по умолчанию. Первый
//! рубеж — отрисовка: строка самоназвания обязана рисоваться однострочно,
//! с обрезкой многоточием на границе колонки. Органы не отрисовывают в
//! пробах, поэтому сторож читает исходник `column` — ту же меру, что
//! `the_panel_closes_every_exit.rs` читает у `Panel`.
//!
//! Сторож сличает не всё тело `column`, а именно ВЕТКУ средней строки
//! (`else` после `i == 0` / `i == last`): три стиля, перенесённые в чужую
//! ветку — скажем, в ветку отпечатка, — оставили бы этот сторож зелёным, а
//! самоназвание снова переносилось бы по словам. `} else {` в этой цепочке
//! встречается ровно один раз: `} else if i == last {` им не является
//! (между `else` и `{` стоит `if`), так что разрез однозначен.

fn self_name_branch() -> String {
    let src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ask.rs"),
    )
    .unwrap();
    let after_column = src
        .split("fn column(")
        .nth(1)
        .expect("у ask.rs есть fn column(");
    let (body, _) = after_column
        .split_once("fn render(")
        .expect("render идёт в файле следом за column — иначе охват слетел на весь хвост файла");
    let (_, middle_branch) = body
        .split_once("} else {")
        .expect("у column есть ветка средней строки (`} else {`)");
    middle_branch.to_string()
}

#[test]
fn the_self_name_line_does_not_wrap() {
    let branch = self_name_branch();
    assert!(
        branch.contains("whitespace_nowrap"),
        "без whitespace_nowrap перенос по словам снова разложит длинное самоназвание на несколько видимых строк, и чужая строка опять подделает колонке строку"
    );
}

#[test]
fn the_self_name_line_clips_overflow_with_an_ellipsis() {
    let branch = self_name_branch();
    assert!(
        branch.contains("overflow_hidden"),
        "без overflow_hidden самоназвание, не уместившееся в колонку, вылезет за её край"
    );
    assert!(
        branch.contains("text_ellipsis"),
        "без text_ellipsis обрезанное самоназвание обрывается молча, без многоточия"
    );
}
