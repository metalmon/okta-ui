//! Строка журнала: время, отметка, что случилось.
//!
//! **Зачем орган.** Журнал — это то, куда смотрят, когда что-то пошло не так,
//! и строки в нём обязаны быть одинаковыми: глаз ищет по столбцу времени и по
//! столбцу отметок, а не читает каждую строку целиком. Витрина рисовала
//! строку своим замыканием, окно 1c-connect — своим.
//!
//! **Отметка — ОДНА мера.** Витрина передавала знак и его цвет двумя
//! доводами, и ничто не мешало поставить зелёный восклицательный знак. Здесь
//! мера одна — [`crate::Mark`], — а знак и цвет выводятся из неё.
//!
//! **Знак здесь свой, не чиповый.** У чипа «сделано» рисуется значком
//! (`check.svg`), а журнал весь набран моноширинным и стоит столбцами:
//! значок в столбце шириной в знак сидит криво и сбивает ряд. Поэтому здесь
//! один знак из шрифта.

use gpui::{div, px, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window};
use gpui_component::{h_flex, ActiveTheme};

use crate::Mark;

#[derive(IntoElement)]
pub struct LogLine {
    time: SharedString,
    mark: Mark,
    text: SharedString,
}

impl LogLine {
    pub fn new(time: impl Into<SharedString>, mark: Mark, text: impl Into<SharedString>) -> Self {
        Self {
            time: time.into(),
            mark,
            text: text.into(),
        }
    }
}

impl RenderOnce for LogLine {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let (glyph, color) = match self.mark {
            Mark::Ok => ("+", t.success),
            Mark::Warn => ("!", t.warning),
            Mark::Bad => ("!", t.danger),
            Mark::Busy => ("…", t.info),
            Mark::Off => ("–", crate::theme::caption(cx)),
            Mark::None => ("·", crate::theme::caption(cx)),
        };

        h_flex()
            .w_full()
            .gap_3()
            .py(px(2.))
            .border_b_1()
            .border_color(t.border.opacity(0.4))
            .font_family(crate::theme::MONO)
            .text_size(crate::theme::size::NOTE)
            .child(
                div()
                    .w(px(62.))
                    .flex_shrink_0()
                    .text_color(crate::theme::caption(cx))
                    .child(self.time),
            )
            .child(div().w(px(14.)).flex_shrink_0().text_color(color).child(glyph))
            // `min_w_0` обязателен: без него строка не переносится, а уезжает
            // под край колонки и молча обрезается.
            .child(div().flex_1().min_w_0().child(self.text))
    }
}
