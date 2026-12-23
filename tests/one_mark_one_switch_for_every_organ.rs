//! Отметку и полоз рисуют два органа — чип и лист дерева, — а носитель у
//! каждого ОДИН: `chip::mark_box` и `chip::switch_box`. Второй записи того же
//! вида не заводится: она разошлась бы с первой при первой же правке, и
//! разошлась бы тихо — вид не падает, он просто перестаёт совпадать.
//!
//! Сторож сличает код без комментариев: честное объяснение правила не обязано
//! ронять пробу (правило ветки, см. `the_dialog_closes_through_one_handler`).

fn code_without_comments(file: &str) -> String {
    let src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file),
    )
    .unwrap();
    let mut out = String::with_capacity(src.len());
    for line in src.lines() {
        let line = match line.find("//") {
            Some(i) => &line[..i],
            None => line,
        };
        out.push_str(line);
        out.push('\n');
    }
    out
}

#[test]
fn the_leaf_draws_the_mark_and_the_switch_through_the_shared_carriers() {
    let tree = code_without_comments("src/tree.rs");
    assert!(
        tree.contains("crate::chip::mark_box("),
        "лист рисует отметку сам, мимо общего носителя: вид отметки станет двумя записями, и они разойдутся"
    );
    assert!(
        tree.contains("crate::chip::switch_box("),
        "лист рисует полоз сам, мимо общего носителя: вид полоза станет двумя записями, и они разойдутся"
    );
}

#[test]
fn the_shared_carriers_are_the_only_place_the_switch_is_drawn() {
    let chip = code_without_comments("src/chip.rs");
    let tree = code_without_comments("src/tree.rs");
    assert!(
        !tree.contains("SWITCH_THUMB"),
        "в листе завелись размеры полоза: это вторая запись его вида, а носитель у вида один"
    );
    assert_eq!(
        chip.matches("SWITCH_THUMB").count(),
        1,
        "размер бегунка назван в чипе больше одного раза: полоз рисует только switch_box"
    );
}
