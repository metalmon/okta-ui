//! Кто и где: ряд внизу рейки.
//!
//! В чертеже (`mock-ui.css`, `.who`) это последний ряд рейки: имя площадки
//! прозой, под ним время среза, справа стрелка. По нему переключаются между
//! площадками, и он же отвечает на вопрос «куда я сейчас смотрю» — вопрос,
//! который в окне администратора дороже любого другого: одно и то же
//! действие на соседней машине означает разное.
//!
//! Открывает он [`crate::Menu`] с выбором, а не свой список: список площадок
//! и меню по трём точкам — одна и та же всплывашка, разница только в
//! отметке выбранного.

use gpui::{
    div, prelude::FluentBuilder, px, App, ClickEvent, ElementId, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window,
};
use gpui_component::{h_flex, v_flex, ActiveTheme, Icon};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct Who {
    id: ElementId,
    /// Горит, пока открыт список, который он открыл.
    selected: bool,
    name: SharedString,
    note: Option<SharedString>,
    icon: Option<SharedString>,
    /// Рейка свёрнута: от ряда остаётся один значок, и стоит он по той же
    /// вертикали, что значки разделов.
    collapsed: bool,
    on_click: Option<crate::Handler>,
}

impl gpui_component::Selectable for Who {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl Who {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            selected: false,
            name: name.into(),
            note: None,
            icon: None,
            collapsed: false,
            on_click: None,
        }
    }

    /// Рейка свёрнута.
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self
    }

    /// Вторая строка: время среза или род подключения.
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub fn icon(mut self, path: impl Into<SharedString>) -> Self {
        self.icon = Some(path.into());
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

impl RenderOnce for Who {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        // **Орган берут целиком** — см. тот же довод у `Leaf` в `tree.rs`:
        // поле задано, обработчика нет, и орган молча рисует то, что человек
        // примет за работающее. В выпускной сборке проверки нет.
        debug_assert!(
            !self.collapsed || self.icon.is_some(),
            "свёрнутая рейка показывает у `Who` только значок, а его нет: низ рейки исчезнет молча"
        );
        let t = cx.theme();
        // Нажимают его всегда: этот ряд затем и существует. Обработчика у
        // него может не быть — нажатие ловит всплывашка, которой он спуск, —
        // но стрелка и отклик на наведение остаются при нём.
        let selected = self.selected;

        h_flex()
            .id(self.id)
            .w_full()
            .gap(px(10.))
            .items_center()
            .border_t_1()
            .border_color(t.border)
            // Поля по чертежу: 11 сверху и снизу. По бокам — столько же,
            // сколько у значков разделов: в свёрнутой рейке всё стоит на
            // одной вертикали, и ряд площадки не исключение.
            .py(px(11.))
            .px(px(11.))
            .cursor_pointer()
            .tab_index(0)
            .hover(|s| s.bg(t.muted))
            .focus_visible(|s| s.bg(t.muted))
            .when(selected, |this| this.bg(t.muted))
            .when_some(self.icon, |this, path| {
                this.child(
                    Icon::empty()
                        .path(path)
                        .size(px(17.))
                        .text_color(crate::theme::caption(cx)),
                )
            })
            .when(self.collapsed, |this| this.justify_center())
            .when(!self.collapsed, |this| this.child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .text_size(crate::theme::size::KV)
                            .font_weight(crate::theme::weight::NAME)
                            .overflow_hidden()
                            .text_ellipsis()
                            .child(self.name),
                    )
                    .when_some(self.note, |this, note| {
                        this.child(
                            div()
                                .text_size(crate::theme::size::LABEL)
                                .text_color(crate::theme::caption(cx))
                                .child(note),
                        )
                    }),
            ))
            // Стрелка — обещание всплывашки, и в свёрнутой рейке ей негде
            // стоять: там один значок во всю ширину.
            .when(!self.collapsed, |this| {
                this.child(
                    Icon::empty()
                        .path("icons/chevron-right.svg")
                        .size(px(15.))
                        .text_color(crate::theme::caption(cx)),
                )
            })
            .when_some(self.on_click, |this, handler| {
                this.on_click(move |e, window, cx| handler(e, window, cx))
            })
    }
}
