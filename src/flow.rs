//! Цепочка доступа: что через что ходит и под кем.
//!
//! В чертеже (`mock-ui.css`, `.flow`) это коробки, соединённые шагами:
//! коробка — звено (папка, служба, учётная запись), шаг — стрелка и строка о
//! том, что между ними происходит. Орган читают, а не нажимают: он отвечает
//! на вопрос «кто это увидит», прежде чем человек нажмёт «Добавить».
//!
//! Шаг берёт простую строку. Выделения внутри строки (имя учётной записи
//! полужирным, как в чертеже) здесь нет: встроенной разметки в строке у нас
//! нет, а подделывать её склейкой кусков — хуже, чем обойтись. Где выделение
//! несёт смысл, звено выносят отдельной коробкой.

use gpui::{
    div, prelude::FluentBuilder, px, App, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window,
};
use gpui_component::{h_flex, v_flex, ActiveTheme};

enum Link {
    /// Звено: имя и чем оно является.
    Box {
        name: SharedString,
        note: Option<SharedString>,
        mono: bool,
    },
    /// Переход между звеньями: знак и строка.
    Step {
        mark: SharedString,
        text: SharedString,
    },
}

#[derive(IntoElement, Default)]
pub struct Flow {
    links: Vec<Link>,
}

impl Flow {
    pub fn new() -> Self {
        Self::default()
    }

    /// Звено цепочки. Подзаголовок моноширинным, если это путь или адрес.
    pub fn link(
        mut self,
        name: impl Into<SharedString>,
        note: Option<impl Into<SharedString>>,
        mono: bool,
    ) -> Self {
        self.links.push(Link::Box {
            name: name.into(),
            note: note.map(Into::into),
            mono,
        });
        self
    }

    /// Переход. Знак — стрелка из чертежа; строка говорит, что происходит.
    pub fn step(mut self, mark: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        self.links.push(Link::Step {
            mark: mark.into(),
            text: text.into(),
        });
        self
    }
}

impl RenderOnce for Flow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();

        v_flex()
            .w_full()
            .pt(px(10.))
            .children(self.links.into_iter().map(|link| match link {
                Link::Box { name, note, mono } => v_flex()
                    .w_full()
                    .px(px(13.))
                    .py(px(10.))
                    .rounded(t.radius_lg)
                    .border_1()
                    .border_color(t.border.opacity(0.6))
                    .bg(crate::theme::card())
                    .child(
                        div()
                            .text_size(crate::theme::size::ITEM)
                            .font_weight(crate::theme::weight::NAME)
                            .child(name),
                    )
                    .when_some(note, |this, note| {
                        this.child(
                            div()
                                .pt(px(2.))
                                .text_size(crate::theme::size::NOTE)
                                .text_color(t.muted_foreground)
                                .when(mono, |this| this.font_family(crate::theme::MONO))
                                .child(note),
                        )
                    })
                    .into_any_element(),
                Link::Step { mark, text } => h_flex()
                    .w_full()
                    .gap(px(10.))
                    .py(px(9.))
                    .items_start()
                    .text_size(crate::theme::size::NOTE)
                    .text_color(t.muted_foreground)
                    .child(
                        div()
                            .w(px(18.))
                            .flex_shrink_0()
                            .font_family(crate::theme::MONO)
                            // Приглушённым, как в чертеже, а не цветом линии:
                            // стрелка показывает направление, и не видеть её
                            // значит не видеть, что звенья связаны.
                            .text_color(t.muted_foreground)
                            .text_center()
                            .child(mark),
                    )
                    .child(div().flex_1().min_w_0().line_height(px(19.)).child(text))
                    .into_any_element(),
            }))
    }
}
