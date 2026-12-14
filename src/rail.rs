//! Рейка: разделы слева, группами, с подвалом внизу.
//!
//! Своя, а не из набора, и вот почему. Рейка набора держит содержимое
//! **виртуальным списком**: он рисует только то, что влезло, и меряет высоты
//! заранее. Свернули рейку — высоты сменились (заголовки групп исчезли), а
//! мерка осталась прежней, и последняя группа переставала рисоваться вовсе.
//! Поймано владельцем 15 декабря: в свёрнутой рейке не было «Обслуживания».
//!
//! Виртуализация тут и не нужна: разделов семнадцать, и столько их и
//! останется — рейка не растёт с площадкой.
//!
//! Два других правила, которые своим органом держатся сами:
//!
//! 1. **всё стоит на одной вертикали.** Кнопка сворачивания, значки разделов
//!    и подвал имеют одинаковый отступ слева — в свёрнутом виде это особенно
//!    видно, там кроме значков ничего нет;
//! 2. **подвал прижат к низу.** Между разделами и подвалом стоит распорка, а
//!    не пустота по счастливой случайности.

use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, ClickEvent, ElementId, InteractiveElement,
    IntoElement, ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled,
    Window,
};
use gpui_component::{h_flex, v_flex, ActiveTheme, Icon};

/// Отступ значка от края — общий для кнопки сворачивания, разделов и подвала.
///
/// Ширину свёрнутой рейки задаёт строй ([`crate::RAIL_MIN`]), и второй
/// постоянной здесь нет: две меры одного значили бы, что однажды они
/// разойдутся.
const INSET: f32 = 11.;

/// Высота строки раздела. Из чертежа: рост органа, в который тыкают.
const ROW: f32 = 33.;

/// Один раздел.
pub struct RailItem {
    id: ElementId,
    icon: SharedString,
    label: SharedString,
    active: bool,
    on_click: Option<crate::Handler>,
}

impl RailItem {
    pub fn new(
        id: impl Into<ElementId>,
        icon: impl Into<SharedString>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            icon: icon.into(),
            label: label.into(),
            active: false,
            on_click: None,
        }
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(std::rc::Rc::new(handler));
        self
    }
}

/// Группа разделов: имя и её строки.
struct Group {
    name: SharedString,
    items: Vec<RailItem>,
}

#[derive(IntoElement)]
pub struct Rail {
    groups: Vec<Group>,
    collapsed: bool,
    head: Option<AnyElement>,
    foot: Option<AnyElement>,
}

impl Rail {
    pub fn new(collapsed: bool) -> Self {
        Self {
            groups: Vec::new(),
            collapsed,
            head: None,
            foot: None,
        }
    }

    /// Шапка: кнопка сворачивания. Стоит в том же столбце, что и значки.
    pub fn head(mut self, head: impl IntoElement) -> Self {
        self.head = Some(head.into_any_element());
        self
    }

    pub fn group(mut self, name: impl Into<SharedString>, items: Vec<RailItem>) -> Self {
        self.groups.push(Group {
            name: name.into(),
            items,
        });
        self
    }

    /// Подвал: имя площадки и время состояния. Прижат к низу.
    pub fn foot(mut self, foot: impl IntoElement) -> Self {
        self.foot = Some(foot.into_any_element());
        self
    }
}

impl RenderOnce for Rail {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let collapsed = self.collapsed;

        v_flex()
            .size_full()
            .bg(t.sidebar)
            // Шапка: рост полосы заголовка, чтобы кнопка сворачивания стояла
            // на одной линии с кнопками окна справа.
            .when_some(self.head, |this, head| {
                this.child(
                    h_flex()
                        .w_full()
                        .h(crate::theme::height::TITLE_BAR)
                        .pl(px(INSET))
                        .items_center()
                        .child(head),
                )
            })
            .child(
                v_flex()
                    .id("rail-sections")
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .overflow_y_scroll()
                    .children(self.groups.into_iter().map(|g| {
                        v_flex()
                            .w_full()
                            .pb(px(6.))
                            // Имя группы в свёрнутом виде не прячется в
                            // пустоту: вместо него встаёт волосяная линия,
                            // иначе семнадцать значков читаются одной лентой.
                            .child(if collapsed {
                                div()
                                    .mx(px(INSET))
                                    .my(px(5.))
                                    .h(px(1.))
                                    .bg(t.border)
                                    .into_any_element()
                            } else {
                                div()
                                    .pl(px(INSET))
                                    .py(px(5.))
                                    .text_size(crate::theme::size::LABEL)
                                    .text_color(t.muted_foreground)
                                    .child(g.name)
                                    .into_any_element()
                            })
                            .children(g.items.into_iter().map(|item| {
                                let active = item.active;
                                h_flex()
                                    .id(item.id)
                                    .w_full()
                                    .h(px(ROW))
                                    .pl(px(INSET))
                                    .pr(px(8.))
                                    .gap(px(10.))
                                    .items_center()
                                    .rounded(t.radius)
                                    .cursor_pointer()
                                    .when(active, |this| this.bg(t.accent))
                                    .when(!active, |this| this.hover(|s| s.bg(t.accent.opacity(0.5))))
                                    .child(
                                        Icon::empty()
                                            .path(item.icon)
                                            .size(px(17.))
                                            .text_color(if active {
                                                t.foreground
                                            } else {
                                                t.muted_foreground
                                            }),
                                    )
                                    .when(!collapsed, |this| {
                                        this.child(
                                            div()
                                                .flex_1()
                                                .truncate()
                                                .text_size(crate::theme::size::TITLE)
                                                .text_color(t.foreground)
                                                .child(item.label),
                                        )
                                    })
                                    .when_some(item.on_click, |this, handler| {
                                        this.on_click(move |e, window, cx| handler(e, window, cx))
                                    })
                            }))
                    })),
            )
            // Подвал прижат к низу распоркой выше, а не отступом: отступ
            // пришлось бы считать от числа разделов.
            .when_some(self.foot, |this, foot| {
                // Рамку и поля рисует сам ряд площадки: они у него из
                // чертежа, и повторять их здесь значило бы их удвоить.
                this.child(div().w_full().child(foot))
            })
    }
}
