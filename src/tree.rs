//! Дерево: узел со своими листьями.
//!
//! В чертеже (`mock-ui.css`, `.srv`/`.leaf`) это не отступы с палочками, а
//! два разных ряда. Узел — заголовок с подзаголовком моноширинным: имя
//! службы, порт, число корпусов. Лист — имя прозой, путь моноширинным с
//! обрезкой, число справа. Разница не украшение: по узлу щёлкают, чтобы
//! раскрыть, по листу — чтобы открыть его панель.
//!
//! Раскрытость держит вызывающий, как и у прочих органов набора: иначе
//! дерево помнит своё состояние мимо того, кто им владеет, и после
//! обновления данных раскрывается не то.

use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, ClickEvent, ElementId, InteractiveElement,
    IntoElement, ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled,
    Window,
};
use gpui_component::{h_flex, v_flex, ActiveTheme, Icon};
use std::rc::Rc;

type Handler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Узел: то, что раскрывается.
#[derive(IntoElement)]
pub struct Srv {
    id: ElementId,
    name: SharedString,
    note: Option<SharedString>,
    open: bool,
    children: Vec<AnyElement>,
    on_toggle: Option<Handler>,
}

impl Srv {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            note: None,
            open: false,
            children: Vec::new(),
            on_toggle: None,
        }
    }

    /// Вторая строка узла: чем он является, моноширинным.
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn on_toggle(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for Srv {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Srv {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let line = t.border.opacity(0.6);
        let open = self.open;
        // Стрелка обещает, что нажатие что-то откроет. Узлу без обработчика
        // обещать нечем, и стрелки у него нет — то же правило, что у чипа.
        let acts = self.on_toggle.is_some();

        v_flex()
            .w_full()
            .mb(px(2.))
            .border_t_1()
            .border_color(line)
            // Раскрытый узел уходит на подложку окна: закрытый читается
            // карточкой в перечне, раскрытый — заголовком над своими листьями.
            .when(!open, |this| this.bg(crate::theme::card()))
            .child(
                h_flex()
                    .id(self.id)
                    .w_full()
                    .gap(px(11.))
                    .px(px(10.))
                    .py(px(8.))
                    .items_center()
                    .when(acts, |this| {
                        this.cursor_pointer()
                            .tab_index(0)
                            .hover(|s| s.bg(t.list_hover))
                            .focus(|s| s.bg(t.list_hover))
                    })
                    .when(acts, |this| {
                        this.child(
                            Icon::empty()
                                .path(if open {
                                    "icons/chevron-down.svg"
                                } else {
                                    "icons/chevron-right.svg"
                                })
                                .size(px(14.)),
                        )
                    })
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(crate::theme::size::TITLE)
                                    .font_weight(crate::theme::weight::NAME)
                                    .child(self.name),
                            )
                            .when_some(self.note, |this, note| {
                                this.child(
                                    div()
                                        .font_family(crate::theme::MONO)
                                        .text_size(crate::theme::size::NOTE)
                                        .text_color(t.muted_foreground)
                                        .child(note),
                                )
                            }),
                    )
                    .when_some(self.on_toggle, |this, handler| {
                        this.on_click(move |e, window, cx| handler(e, window, cx))
                    }),
            )
            .when(open, |this| {
                this.child(v_flex().w_full().border_t_1().border_color(line).children(
                    self.children,
                ))
            })
    }
}

/// Лист: то, что открывает свою панель.
#[derive(IntoElement)]
pub struct Leaf {
    id: ElementId,
    name: SharedString,
    note: Option<SharedString>,
    value: Option<SharedString>,
    current: bool,
    on_click: Option<Handler>,
}

impl Leaf {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            note: None,
            value: None,
            current: false,
            on_click: None,
        }
    }

    /// Путь или адрес: моноширинным, с обрезкой — его сверяют глазами, но
    /// переносить не дают, иначе ряд перестаёт быть рядом.
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Число справа. Моноширинное и табличное: столбец чисел читают столбцом.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Лист, чья панель открыта.
    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Leaf {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();

        h_flex()
            .id(self.id)
            .w_full()
            .gap(px(11.))
            .py(px(6.))
            .pr(px(10.))
            // Отступ слева по чертежу: лист встаёт под текстом своего узла, а
            // не под его стрелкой.
            .pl(px(31.))
            .items_center()
            .border_b_1()
            .border_color(t.border.opacity(0.6))
            .cursor_pointer()
            .tab_index(0)
            .when(self.current, |this| this.bg(t.accent))
            .hover(|s| s.bg(t.list_hover))
            .focus(|s| s.bg(t.list_hover))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(div().text_size(crate::theme::size::ITEM).child(self.name))
                    .when_some(self.note, |this, note| {
                        this.child(
                            div()
                                .font_family(crate::theme::MONO)
                                .text_size(crate::theme::size::LABEL)
                                .text_color(t.muted_foreground)
                                .overflow_hidden()
                                .text_ellipsis()
                                .child(note),
                        )
                    }),
            )
            .when_some(self.value, |this, value| {
                this.child(
                    div()
                        .flex_shrink_0()
                        .font_family(crate::theme::MONO)
                        .text_size(crate::theme::size::NOTE)
                        .text_color(t.muted_foreground)
                        .child(value),
                )
            })
            .when_some(self.on_click, |this, handler| {
                this.on_click(move |e, window, cx| handler(e, window, cx))
            })
    }
}
