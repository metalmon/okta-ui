//! Меню по трём точкам: действия, которых не должно быть на виду.
//!
//! В чертеже (`mock-ui.css`, `.menu`) это коробка на подложке панели со
//! скруглением 8 и тенью, пункты 13,5 px с полями 7/10, разрушительный —
//! цветом беды. Разделитель между родами действий — волосяная линия.
//!
//! Всплывание, закрытие по щелчку мимо и по Esc берём у набора
//! (`Popover`): это поведение окна, а не наше украшение, и писать его
//! заново значит переписывать его неправильно.
//!
//! Правило из спеки: троеточие показывают только там, где меню есть.
//! Пустая кнопка обещает действия, которых нет, — поэтому [`Menu`] не
//! умеет быть пустым: нет пунктов, нет и органа.

use gpui::{
    div, prelude::FluentBuilder, px, App, ElementId, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window,
};
use gpui_component::{popover::Popover, v_flex, ActiveTheme};
use std::rc::Rc;

type Act = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone)]
enum Item {
    /// Обычное действие.
    Act {
        label: SharedString,
        danger: bool,
        on_click: Act,
    },
    /// Волосяная линия между родами действий.
    Line,
}

#[derive(IntoElement)]
pub struct Menu {
    id: ElementId,
    /// Под счётчиком ссылок: содержимое всплывашки строится заново на каждом
    /// кадре, пока она открыта, а замыкание набора — `Fn`, не `FnOnce`.
    items: Rc<Vec<Item>>,
}

impl Menu {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Rc::new(Vec::new()),
        }
    }

    pub fn item(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Rc::make_mut(&mut self.items).push(Item::Act {
            label: label.into(),
            danger: false,
            on_click: Rc::new(on_click),
        });
        self
    }

    /// Разрушительное действие: цветом беды и, по чертежу, последним.
    pub fn danger(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Rc::make_mut(&mut self.items).push(Item::Act {
            label: label.into(),
            danger: true,
            on_click: Rc::new(on_click),
        });
        self
    }

    pub fn line(mut self) -> Self {
        Rc::make_mut(&mut self.items).push(Item::Line);
        self
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl RenderOnce for Menu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items = self.items.clone();

        Popover::new(self.id.clone())
            .trigger(crate::IconButton::bare(
                (self.id, "dots"),
                "icons/ellipsis-vertical.svg",
            ))
            .content(move |_, _, cx| {
                let t = cx.theme();
                let line = t.border;
                v_flex().min_w(px(214.)).p(px(5.)).gap(px(1.)).children(
                    items.iter().enumerate().map(|(i, item)| match item {
                        Item::Line => div()
                            .my(px(4.))
                            .mx(px(6.))
                            .h(px(1.))
                            .bg(line.opacity(0.6))
                            .into_any_element(),
                        Item::Act {
                            label,
                            danger,
                            on_click,
                        } => {
                            let on_click = on_click.clone();
                            div()
                                .id(("item", i))
                                .w_full()
                                .px(px(10.))
                                .py(px(7.))
                                .rounded(px(6.))
                                .text_size(crate::theme::size::ITEM)
                                .cursor_pointer()
                                .tab_index(0)
                                .when(*danger, |this| this.text_color(t.danger))
                                .hover(|s| {
                                    if *danger {
                                        s.bg(t.danger.opacity(0.07))
                                    } else {
                                        s.bg(t.accent)
                                    }
                                })
                                .focus(|s| {
                                    if *danger {
                                        s.bg(t.danger.opacity(0.07))
                                    } else {
                                        s.bg(t.accent)
                                    }
                                })
                                .child(label.clone())
                                // Нажали — делаем и закрываем. Меню, которое
                                // осталось открытым после действия, заставляет
                                // гадать, случилось ли оно.
                                .on_click(cx.listener(move |state, _, window, cx| {
                                    on_click(window, cx);
                                    state.dismiss(window, cx);
                                }))
                                .into_any_element()
                        }
                    }),
                )
            })
    }
}
