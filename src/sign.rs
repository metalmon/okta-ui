//! Состояние: знак и слово.
//!
//! **Зачем орган.** «Работает» и «не работает» окно говорит в десятке мест —
//! в карточке связи, в списке служб, в заголовке раздела. Витрина рисовала
//! это своим замыканием `state_mark`, окно 1c-connect — своими строками.
//!
//! **Цветных кружков в окне нет.** Состояние говорит знаком И словом, цвет —
//! только оттенок знака. Иначе «сломано» на одном экране сказано дважды, и
//! человеку, который цвет различает плохо, не сказано ни разу.
//!
//! **Знак тот же, что у чипа** ([`crate::Chip`]): одна и та же мера
//! [`crate::Mark`] не должна выглядеть на двух экранах по-разному.

use gpui::{
    div, prelude::FluentBuilder, px, App, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window,
};
use gpui_component::{h_flex, ActiveTheme, Icon};

use crate::Mark;

#[derive(IntoElement)]
pub struct Sign {
    mark: Mark,
    word: SharedString,
}

impl Sign {
    pub fn new(mark: Mark, word: impl Into<SharedString>) -> Self {
        Self {
            mark,
            word: word.into(),
        }
    }
}

impl RenderOnce for Sign {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let color = match self.mark {
            Mark::Ok => t.success,
            Mark::Warn => t.warning,
            Mark::Bad => t.danger,
            Mark::Busy => t.info,
            Mark::Off | Mark::None => crate::theme::caption(cx),
        };

        h_flex()
            .gap(px(11.))
            .items_center()
            .child(
                div()
                    .flex_shrink_0()
                    .size(crate::theme::height::GLYPH)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(color)
                    .text_size(crate::theme::size::MARK)
                    .map(|this| match self.mark {
                        Mark::Ok => this.child(
                            Icon::empty()
                                .path("icons/check.svg")
                                .size(crate::theme::size::MARK),
                        ),
                        Mark::Warn | Mark::Bad => this.child("!"),
                        Mark::Busy => this.child("…"),
                        Mark::Off => this.child("–"),
                        Mark::None => this,
                    }),
            )
            .child(div().text_size(crate::theme::size::TITLE).child(self.word))
    }
}
