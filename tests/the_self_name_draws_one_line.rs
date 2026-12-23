//! Счёт знаков (`MAX_SAID_NAME_CHARS`, `src/ask.rs`) — второй рубеж, не
//! первый: он не мешает колонке самой разложить длинное самоназвание на
//! НЕСКОЛЬКО видимых строк, перенос по словам включён по умолчанию. Первый
//! рубеж — отрисовка: строка самоназвания обязана рисоваться однострочно,
//! с обрезкой многоточием на границе колонки. Органы не отрисовывают в
//! пробах, поэтому сторож читает исходник `column` — ту же меру, что
//! `the_panel_closes_every_exit.rs` читает у `Panel`.

fn column_body() -> String {
    let src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ask.rs"),
    )
    .unwrap();
    let after_column = src
        .split("fn column(")
        .nth(1)
        .expect("у ask.rs есть fn column(");
    after_column
        .split("fn render(")
        .next()
        .expect("render идёт в файле следом за column")
        .to_string()
}

#[test]
fn the_self_name_line_does_not_wrap() {
    let body = column_body();
    assert!(
        body.contains("whitespace_nowrap"),
        "без whitespace_nowrap перенос по словам разложит длинное самоназвание на несколько видимых строк в обход MAX_SAID_NAME_CHARS"
    );
}

#[test]
fn the_self_name_line_clips_overflow_with_an_ellipsis() {
    let body = column_body();
    assert!(
        body.contains("overflow_hidden"),
        "без overflow_hidden самоназвание, не уместившееся в колонку, вылезет за её край"
    );
    assert!(
        body.contains("text_ellipsis"),
        "без text_ellipsis обрезанное самоназвание обрывается молча, без многоточия"
    );
}
