//! Поиск по перечню: строка со значком.
//!
//! В чертеже (`mock-ui.css`, `.find`) это не поле формы, а отдельный род:
//! подложка карточки, рост 33, значок лупы слева приглушённым, отбивка снизу
//! 14. Разница с полем формы в том, что поиск ничего не вводит в машину — он
//! сужает то, что уже на экране.
//!
//! Внутри настоящий `Input` набора: каретка, выделение, правка клавиатурой.
//! Рамку он не рисует — её рисует сам орган, иначе рамок было бы две.
//!
//! Подсказку в пустой строке ставят на состоянии (`InputState::placeholder`),
//! а не здесь: она часть самого поля, а не его оправы.

use gpui::{div, px, App, Entity, IntoElement, ParentElement, RenderOnce, Styled, Window};
use gpui_component::{
    h_flex,
    input::{Input, InputState},
    ActiveTheme, Icon,
};

#[derive(IntoElement)]
pub struct Find {
    state: Entity<InputState>,
}

impl Find {
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
        }
    }
}

impl RenderOnce for Find {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();

        h_flex()
            .w_full()
            .h(crate::theme::height::CONTROL)
            .px(px(10.))
            .gap(px(8.))
            .items_center()
            .rounded(t.radius)
            .border_1()
            .border_color(t.border)
            .bg(crate::theme::card())
            .child(
                Icon::empty()
                    .path("icons/search.svg")
                    .size(px(14.))
                    .text_color(t.muted_foreground),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(Input::new(&self.state).appearance(false)),
            )
    }
}
