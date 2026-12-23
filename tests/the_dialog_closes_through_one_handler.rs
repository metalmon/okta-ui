//! «Обычный диалог» держит два правила строя (`src/dialog.rs`): подвал
//! есть только там, где есть решение (`Dialog::has_foot`), а крестик и
//! тихая «Отмена» закрывают диалог одним и тем же обработчиком — не
//! двумя, которые однажды разойдутся. Проба в модуле (`#[cfg(test)] mod
//! tests`) читает саму меру и саму надпись; этот сторож — что отрисовка
//! опирается на них, а не считает и не пишет их заново на месте.

/// Тело `render`, без пробы: от `fn render(` до `#[cfg(test)]`. Проба
/// внизу файла законно держит буквальное `"Отмена"` — сверяет надпись,
/// которую отдаёт `cancel_label()` — и этот сторож её не должен видеть,
/// иначе упал бы на чужом, законном употреблении запретного слова.
fn render() -> String {
    let src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/dialog.rs"),
    )
    .unwrap();
    let after_fn = src
        .split("fn render(")
        .nth(1)
        .expect("у Dialog есть render");
    assert!(
        after_fn.contains("#[cfg(test)]"),
        "охват тоже проба: в файле нет метки `#[cfg(test)]` — отрезка зерна не даст, обойдёт весь файл молча"
    );
    after_fn.split("#[cfg(test)]").next().unwrap().to_string()
}

#[test]
fn the_footer_is_drawn_through_its_measure() {
    let render = render();
    assert!(
        render.contains("let has_foot = self.has_foot();"),
        "мера подвала в отрисовке взята не у метода — подмена метода на всегда-true/false осталась бы незамеченной"
    );
    assert!(
        render.contains(".when(has_foot,"),
        "подвал прорисован без своей меры — сообщение без действия получило бы пустую полосу отступа вместо отсутствующего подвала"
    );
}

#[test]
fn the_cancel_label_is_not_retyped_in_the_render() {
    assert!(
        !render().contains("\"Отмена\""),
        "надпись тихого выхода переписана в отрисовке буквально вместо `cancel_label()` — разойдётся с тем, что видит проба, при следующей правке слова"
    );
}

#[test]
fn both_doors_close_through_the_same_handler() {
    let render = render();
    let clones = render.matches("self.on_close.clone()").count();
    assert_eq!(
        clones, 2,
        "крестик и тихая «Отмена» обязаны брать ОДИН и тот же обработчик — {clones} клон(ов) `self.on_close` вместо двух говорит, что у закрытия завелась вторая мера"
    );
}
