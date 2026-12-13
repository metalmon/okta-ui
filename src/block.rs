//! Группа строк: подпись и перечень, разделённый волосяными линиями.
//!
//! Без неё раздел читается россыпью: пятнадцать чипов подряд выглядят одним
//! списком, хотя говорят о разном. В чертеже группу держат два правила —
//! `h3` с линией сверху и `.chip + .chip` с линией между соседями
//! (`spec-tokens.md`).

use gpui::{div, prelude::FluentBuilder, px, AnyElement, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window, App};
use gpui_component::{v_flex, ActiveTheme};

#[derive(IntoElement)]
pub struct Block {
    title: Option<SharedString>,
    first: bool,
    children: Vec<AnyElement>,
}

impl Block {
    /// Группа с подписью. Подпись — что это за род записей, а не заголовок
    /// раздела: тот один на экране.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: Some(title.into()),
            first: false,
            children: Vec::new(),
        }
    }

    /// Группа без подписи — сводные чипы в начале раздела.
    pub fn bare() -> Self {
        Self {
            title: None,
            first: true,
            children: Vec::new(),
        }
    }

    /// Первая группа в разделе: линии сверху у неё нет, отбивать не от чего.
    pub fn first(mut self, first: bool) -> Self {
        self.first = first;
        self
    }
}

impl ParentElement for Block {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Block {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let line = cx.theme().border.opacity(0.6);
        let last = self.children.len().saturating_sub(1);

        v_flex()
            .w_full()
            .when(!self.first, |this| {
                this.mt(px(20.)).pt(px(14.)).border_t_1().border_color(line)
            })
            .when_some(self.title, |this, title| {
                this.child(
                    div()
                        .pb(px(7.))
                        .text_size(crate::theme::size::LABEL)
                        .text_color(cx.theme().muted_foreground)
                        .child(title),
                )
            })
            .children(self.children.into_iter().enumerate().map(|(i, child)| {
                // Волосяная линия между соседями, как `.chip + .chip`: она и
                // собирает перечень в одну вещь.
                div()
                    .when(i > 0 && i <= last, |this| {
                        this.border_t_1().border_color(line)
                    })
                    .child(child)
            }))
    }
}
