//! Пустое место: тут пока ничего нет.
//!
//! **Зачем орган.** Пустым бывает КАЖДЫЙ список, и пустота — это состояние
//! экрана, а не его отсутствие. Окно 1c-connect считает её своей функцией
//! `nothing_to_show`, витрина не показывала вовсе, а в ящике её не было:
//! нашлось 25.12.2026, когда считали, чего не хватает.
//!
//! **Пустота говорит три вещи, и порядок у них такой:** чего нет, почему
//! (если это не очевидно) и что сделать. Третье — обычная кнопка ящика, а не
//! ссылка внутри слов: действие на экране должно выглядеть одинаково, где бы
//! оно ни стояло.
//!
//! **Картинки нет.** В этом окне нет рисунков вовсе, и заводить их ради
//! пустого списка — значит заводить целый разряд ради одного случая.
//!
//! **Пустота приглушена, но читаема.** Она не беда и не тревога: кричать ей
//! нечем и незачем. Поэтому слово идёт тоном подписи, а не полным.

use gpui::{
    div, px, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
};
use gpui_component::v_flex;

#[derive(IntoElement)]
pub struct Blank {
    word: SharedString,
    note: Option<SharedString>,
    action: Option<crate::Button>,
}

impl Blank {
    /// Чего нет: «Соединений пока нет», «Ничего не найдено».
    pub fn new(word: impl Into<SharedString>) -> Self {
        Self {
            word: word.into(),
            note: None,
            action: None,
        }
    }

    /// Почему пусто и что это значит. Нужно там, где пустота не говорит сама
    /// за себя: «ничего не найдено» объясняет себя, «соединений пока нет» —
    /// нет.
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Что сделать, чтобы пусто не было. Обычная кнопка ящика.
    pub fn action(mut self, action: crate::Button) -> Self {
        self.action = Some(action);
        self
    }
}

impl RenderOnce for Blank {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        v_flex()
            .w_full()
            // Занимает, сколько дали, и стоит посередине: пустой список,
            // прижатый к верху, читается как список из одной строки.
            .flex_1()
            .min_h_0()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .py(px(32.))
            .text_color(crate::theme::caption(cx))
            .child(
                div()
                    .text_size(crate::theme::size::TITLE)
                    .child(self.word),
            )
            .children(self.note.map(|note| {
                div()
                    .max_w(px(320.))
                    .text_size(crate::theme::size::NOTE)
                    .text_center()
                    .child(note)
            }))
            .children(self.action.map(|action| div().pt(px(10.)).child(action)))
    }
}
