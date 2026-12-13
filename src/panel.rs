//! Панель просмотра: шапка, содержимое, подвал.
//!
//! Строй у всех панелей один, и держать его должен орган, а не память
//! пятнадцати разделов:
//!
//! - **шапка** — заголовок, подзаголовок, троеточие (если у панели есть меню)
//!   и крестик закрытия. Крестик есть **всегда**;
//! - **содержимое** — своё у каждого раздела;
//! - **подвал** — стрелка возврата слева, действие справа. Кнопка внизу
//!   **одна**: перезапускать исправное незачем, и у таких панелей её нет
//!   вовсе (`spec-gpui-screens.md`).
//!
//! Троеточие показывают только там, где меню есть: пустая кнопка обещает
//! действия, которых нет.

use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, ClickEvent, IntoElement, ParentElement,
    RenderOnce, SharedString, Styled, Window,
};
use gpui_component::{h_flex, v_flex, ActiveTheme};
use std::rc::Rc;

type Handler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Panel {
    title: SharedString,
    crumb: Option<SharedString>,
    action: Option<crate::Button>,
    has_menu: bool,
    on_close: Option<Handler>,
    on_back: Option<Handler>,
    on_menu: Option<Handler>,
    children: Vec<AnyElement>,
}

impl Panel {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            crumb: None,
            action: None,
            has_menu: false,
            on_close: None,
            on_back: None,
            on_menu: None,
            children: Vec::new(),
        }
    }

    /// Вторая строка шапки: чем эта запись является, а не повтор заголовка.
    pub fn crumb(mut self, crumb: impl Into<SharedString>) -> Self {
        self.crumb = Some(crumb.into());
        self
    }

    /// Действие внизу справа. Нет действия — нет и кнопки.
    pub fn action(mut self, button: crate::Button) -> Self {
        self.action = Some(button);
        self
    }

    /// Показать троеточие. Только там, где меню действительно есть.
    pub fn menu(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.has_menu = true;
        self.on_menu = Some(Rc::new(handler));
        self
    }

    pub fn on_close(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// Стрелка возврата слева внизу.
    pub fn on_back(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_back = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for Panel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Panel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let has_foot = self.action.is_some() || self.on_back.is_some();

        v_flex()
            .size_full()
            // Поля шире чертёжных 14/18/16: решение владельца 14 декабря,
            // панели не хватало воздуха по краям.
            .pt(px(18.))
            .px(px(22.))
            .pb(px(18.))
            .child(
                h_flex()
                    .w_full()
                    .gap_2()
                    .items_start()
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap(px(2.))
                            .child(
                                div()
                                    .text_size(crate::theme::size::PANEL)
                                    .font_weight(crate::theme::weight::HEADING)
                                    .child(self.title),
                            )
                            .when_some(self.crumb, |this, crumb| {
                                this.child(
                                    div()
                                        .text_size(crate::theme::size::NOTE)
                                        .text_color(t.muted_foreground)
                                        .child(crumb),
                                )
                            }),
                    )
                    .when(self.has_menu, |this| {
                        let on_menu = self.on_menu.clone();
                        this.child(
                            crate::IconButton::bare("panel-menu", "icons/ellipsis-vertical.svg")
                                .on_click(move |e, window, cx| {
                                    if let Some(h) = &on_menu {
                                        h(e, window, cx)
                                    }
                                }),
                        )
                    })
                    .child({
                        let on_close = self.on_close.clone();
                        crate::IconButton::bare("panel-close", "icons/x.svg").on_click(
                            move |e, window, cx| {
                                if let Some(h) = &on_close {
                                    h(e, window, cx)
                                }
                            },
                        )
                    }),
            )
            .child(v_flex().flex_1().min_h_0().pt_3().children(self.children))
            .when(has_foot, |this| {
                this.child(
                    h_flex()
                        .w_full()
                        .pt(px(18.))
                        .gap_2()
                        .items_center()
                        .when_some(self.on_back, |this, handler| {
                            this.child(
                                crate::IconButton::bare("panel-back", "icons/arrow-left.svg")
                                    // Стрелка крупнее прочих: по ней возвращаются,
                                    // и промахиваться по ней не должны.
                                    .sized(px(33.), px(20.))
                                    .on_click(move |e, window, cx| handler(e, window, cx)),
                            )
                        })
                        .child(div().flex_1())
                        .when_some(self.action, |this, button| this.child(button)),
                )
            })
    }
}
