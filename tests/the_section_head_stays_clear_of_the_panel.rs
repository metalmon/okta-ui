//! Заголовок раздела не заезжает под висячую панель.
//!
//! Середина при висячей панели берёт всю ширину нарочно (`layout_with`:
//! у висячей панели `reserve` нулевой), и панель ложится на её правую часть.
//! Перечню это не вредит — его читают слева. А заголовок держит действие,
//! прижатое к ПРАВОМУ краю («+ новая запись»), и оно уезжало под панель
//! целиком: карточка открыта — добавить нечем. Нашёл владелец 25.12.2026 на
//! окне 1c-connect.
//!
//! Проверяется устройством, а не экраном: живого окна в прогоне нет. Сторож
//! читает ветку заголовка и требует, чтобы правое поле бралось у ТОЙ ЖЕ
//! раскладки, что решает, висит панель или стоит колонкой, — второй меры
//! этого вопроса в отрисовке не заводим.

fn head_branch() -> String {
    let src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/shell.rs"),
    )
    .unwrap();
    let at = src
        .find(".when_some(self.work_head,")
        .expect("в отрисовке `Shell` есть ветка заголовка раздела");
    let tail = &src[at..];
    let to = tail
        .find(".when_some(self.work_foot,")
        .unwrap_or_else(|| tail.len().min(2000));
    tail[..to]
        .lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_head_keeps_a_margin_as_wide_as_the_floating_panel() {
    let branch = head_branch();
    assert!(
        branch.contains("r.floats"),
        "заголовок не спрашивает, висит ли панель: его правый край уедет под неё: {branch}"
    );
    assert!(
        branch.contains("r.panel"),
        "поле заголовка не меряется шириной панели — число подобрано на глаз и разойдётся с раскладкой: {branch}"
    );
}

#[test]
fn the_guard_reads_code_and_not_the_comments() {
    assert!(
        !head_branch().contains("//"),
        "из ветки заголовка не вычищены пояснения — сторож вылечится упоминанием `floats` в комментарии"
    );
}
