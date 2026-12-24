//! Шаг обряда: номер, что делается и где мы сейчас.
//!
//! **Зачем орган.** Обряд — это длинное дело, разложенное на шаги, и человек
//! смотрит на него, чтобы ответить на один вопрос: где мы сейчас. Витрина
//! рисовала шаг своим замыканием, окно 1c-connect — своим, и выверенные в
//! витрине мелочи (номер у всех трёх, линейка у идущего) во второй раз не
//! повторились.
//!
//! **Место на шкале — ОДНА мера.** Первым заходом было два признака, `done` и
//! `now`, и они допускали несуществующее: сделанный и идущий разом. Один
//! [`Stage`] на три положения такого не допускает вовсе.
//!
//! **Цветных кружков нет.** Цветовые пятна не в строе этого окна. Номер стоит
//! у всех трёх: без него у сделанного он пропадал, и глаз искал первый.
//! Идущий отличает не только насыщенность — ещё и линейка слева: по одной
//! насыщенности его было не отличить от будущего, а это главное, что на этом
//! экране ищут.

use gpui::{div, prelude::FluentBuilder, px, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window};
use gpui_component::{h_flex, v_flex, ActiveTheme};

/// Где шаг стоит на шкале обряда. Положений три, и они исключают друг друга.
#[derive(Clone, Copy, PartialEq)]
pub enum Stage {
    /// Позади: сделано.
    Done,
    /// Здесь и сейчас. Такой шаг в обряде один.
    Now,
    /// Впереди: ещё не начинался.
    Ahead,
}

#[derive(IntoElement)]
pub struct Step {
    number: SharedString,
    title: SharedString,
    note: Option<SharedString>,
    stage: Stage,
}

impl Step {
    pub fn new(number: impl Into<SharedString>, title: impl Into<SharedString>, stage: Stage) -> Self {
        Self {
            number: number.into(),
            title: title.into(),
            note: None,
            stage,
        }
    }

    /// Пояснение под словом шага: чем он занят, сколько осталось.
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }
}

impl RenderOnce for Step {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let now = self.stage == Stage::Now;
        let done = self.stage == Stage::Done;

        // Две коробки, а не одна: `border_color` красит все стороны разом, и
        // линейка идущего шага покрасила бы заодно волосяную линию снизу —
        // через всю строку, чёрным. Снаружи линейка, внутри разделитель.
        div()
            .w_full()
            // Линейка стоит у всех, у чужих прозрачная: иначе идущий шаг
            // сдвигался бы на два пикселя.
            .border_l_2()
            .border_color(if now {
                t.foreground
            } else {
                gpui::transparent_white()
            })
            .child(
                h_flex()
                    .w_full()
                    .gap(px(13.))
                    .py(px(13.))
                    .pl(px(9.))
                    // Номер по центру обеих строк: по верхней он висит и
                    // тянет взгляд вверх, мимо подписи, ради которой шаг и
                    // читают.
                    .items_center()
                    .border_b_1()
                    .border_color(t.border.opacity(0.6))
                    .child(
                        div()
                            .flex_shrink_0()
                            .size(px(22.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .font_family(crate::theme::MONO)
                            .text_size(crate::theme::size::MARK)
                            .map(|this| match self.stage {
                                Stage::Done => this.text_color(t.success),
                                Stage::Now => this
                                    .text_color(t.foreground)
                                    .font_weight(crate::theme::weight::NAME),
                                Stage::Ahead => this.text_color(crate::theme::caption(cx)),
                            })
                            .child(self.number),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_size(crate::theme::size::TITLE)
                                    .font_weight(crate::theme::weight::NAME)
                                    .when(done, |this| this.text_color(crate::theme::caption(cx)))
                                    .child(self.title),
                            )
                            .children(self.note.map(|note| {
                                div()
                                    .text_size(crate::theme::size::NOTE)
                                    .text_color(crate::theme::caption(cx))
                                    .child(note)
                            })),
                    ),
            )
    }
}
