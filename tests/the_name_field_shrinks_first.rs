//! Во время правки имени поле жмётся первым, а не ✓ и ✕. Два разных
//! стиля на коробке поля отвечают за два разных признака, и терять их
//! можно порознь:
//!
//! - `flex_1` — коробка участвует в разборе свободного места строки (без
//!   него она не растягивается и не уступает место, и ✓/✕ стоят не на
//!   гарантированном месте у края, а там, где коробке будет угодно);
//! - `min_w_0` — коробке разрешено сжаться ниже естественной ширины своего
//!   содержимого (без него длинное имя держит свою ширину несмотря на
//!   `flex_1`, и именно оно, а не коробка, отжимает ✓ и ✕ за край панели).
//!
//! Органы не отрисовывают в пробах, поэтому сторож читает исходник
//! `Panel::render`, ветку правки (`.when(renaming, …)`), а не саму меру —
//! лишней меры на этот факт нет: держать её значением, которое никогда не
//! читают иначе, как «верни true», значит завести пассажира.
//!
//! Сторож снимает комментарии до поиска (тем же приёмом, что
//! `tests/the_dialog_closes_through_one_handler.rs` и
//! `tests/the_shell_reads_the_layout.rs`) — иначе честный (или неосторожный)
//! комментарий рядом с коробкой, назвавший `flex_1`/`min_w_0` текстом, читался
//! бы сторожем как сам код и подделывал бы зелёный прогон вместо настоящей
//! проверки написания.

/// Снимает `//` и `/* */` комментарии — тот же приём, что в
/// `tests/the_dialog_closes_through_one_handler.rs`.
fn strip_comments(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let mut rest = src;
    while !rest.is_empty() {
        if rest.starts_with("//") {
            match rest.find('\n') {
                Some(nl) => rest = &rest[nl..],
                None => rest = "",
            }
        } else if rest.starts_with("/*") {
            match rest.find("*/") {
                Some(end) => rest = &rest[end + 2..],
                None => rest = "",
            }
        } else {
            let ch = rest.chars().next().unwrap();
            out.push(ch);
            rest = &rest[ch.len_utf8()..];
        }
    }
    out
}

/// Ветка правки имени в `Panel::render` (`.when(renaming, |this| { … })`),
/// без комментариев. Границы — текстовые метки по соседям: начало сразу
/// после `.when(renaming, |this| {`, конец — перед следующим сиблингом
/// `.when_some(self.crumb, …)`. Внутри этой ветки `.flex_1()`/`.min_w_0()`
/// встречаются ровно у одной коробки — у поля правки; у кнопок ✓/✕ этих
/// стилей нет вовсе, так что простое вхождение в границах ветки уже
/// однозначно про нужную коробку, и глиной текст стягивать незачем.
fn renaming_branch() -> String {
    let src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/panel.rs"),
    )
    .unwrap();
    let src = strip_comments(&src);
    let after = src
        .split(".when(renaming, |this| {")
        .nth(1)
        .expect("у Panel::render есть ветка правки (.when(renaming, …))");
    let (branch, _) = after
        .split_once(".when_some(self.crumb,")
        .expect("ветка правки кончается перед .when_some(self.crumb, …)");
    branch.to_string()
}

#[test]
fn the_name_field_box_grows_and_shrinks_as_flex() {
    assert!(
        renaming_branch().contains(".flex_1()"),
        "коробка поля правки лишилась flex_1 — она больше не участвует в разборе \
         свободного места строки, и ✓/✕ стоят не на гарантированном месте у края панели"
    );
}

#[test]
fn the_name_field_box_shrinks_below_its_content() {
    assert!(
        renaming_branch().contains(".min_w_0()"),
        "коробка поля правки лишилась min_w_0 — длинное имя держит свою полную ширину \
         несмотря на flex_1, и это оно, а не коробка, отжимает ✓ и ✕ за край панели"
    );
}
