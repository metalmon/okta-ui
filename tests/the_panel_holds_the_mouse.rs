//! Висячая панель лежит поверх раздела, и мышь сквозь неё не проходит.
//!
//! Залитый прямоугольник в GPUI мыши сам по себе не держит: попадание идёт по
//! коробкам, а не по краске. Пока у панели не было `occlude`, щелчок по её
//! пустому месту уходил насквозь — и под панелью срабатывали чипы раздела.
//! Человек жал туда, где ничего нет, и менял то, чего не видит.
//!
//! Живой пробой это не взять: нажатие по окну ящик ставить не умеет. Сторож
//! читает исходник — и читает ТОЛЬКО ветку панели, а из неё убирает
//! пояснения: докстрока рядом поминает `occlude` словами, и без вычистки
//! сторож лечился бы собственным объяснением.

fn panel_branch() -> String {
    let src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/shell.rs"),
    )
    .unwrap();
    let tail = src
        .split(".when_some(self.panel,")
        .nth(1)
        .expect("в отрисовке Shell есть ветка панели");
    let branch = tail
        .split(".child(panel.cached(")
        .next()
        .expect("панель кладёт в коробку своё содержимое");
    branch
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_floating_panel_blocks_the_mouse_beneath_it() {
    assert!(
        panel_branch().contains(".occlude()"),
        "коробка висячей панели мышь не держит: щелчок по её пустому месту уйдёт в раздел под ней и сработает там"
    );
}

#[test]
fn the_guard_reads_code_and_not_the_comments() {
    assert!(
        !panel_branch().contains("//"),
        "из ветки панели не вычищены пояснения — сторож вылечится упоминанием `occlude` в комментарии"
    );
}
