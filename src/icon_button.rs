//! Кнопка со значком: в шапке раздела и в шапке панели.
//!
//! Два рода, оба из чертежа (`mock-ui.css`, `spec-tokens.md`):
//!
//! | Род | Размер | Рамка | Значок |
//! |---|---|---|---|
//! | [`IconButton::head`] (`.hb`) | 33×33 | `line`, при наведении `strong` | 18 |
//! | [`IconButton::bare`] (`.ico`) | 26×26 | нет | 15 |
//!
//! Круглых кнопок в окне нет: скругление у всех органов одно, 4.

use gpui::{
    div, prelude::FluentBuilder, px, App, ClickEvent, ElementId, InteractiveElement, IntoElement,
    ParentElement, Pixels, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window,
};
use gpui_component::{ActiveTheme, Icon, Sizable};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    icon: SharedString,
    bordered: bool,
    size: Pixels,
    glyph: Pixels,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
}

impl IconButton {
    /// Кнопка шапки раздела: с рамкой, на подложке панели.
    pub fn head(id: impl Into<ElementId>, icon: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon: icon.into(),
            bordered: true,
            size: px(33.),
            glyph: px(18.),
            on_click: None,
        }
    }

    /// Кнопка без рамки: «ещё», «закрыть», стрелка возврата.
    pub fn bare(id: impl Into<ElementId>, icon: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon: icon.into(),
            bordered: false,
            size: px(26.),
            glyph: px(15.),
            on_click: None,
        }
    }

    /// Своя коробка и свой значок — для стрелки возврата: она крупнее
    /// прочих кнопок без рамки (`.foot .back` в чертеже — 33).
    pub fn sized(mut self, box_size: Pixels, glyph: Pixels) -> Self {
        self.size = box_size;
        self.glyph = glyph;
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

impl RenderOnce for IconButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let bordered = self.bordered;

        div()
            .id(self.id)
            .flex_shrink_0()
            .size(self.size)
            .rounded(t.radius)
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .when(bordered, |this| {
                this.border_1()
                    .border_color(t.border)
                    .bg(t.popover)
                    .text_color(t.foreground)
                    // При наведении рамка темнеет, подложка светлеет — так в
                    // чертеже: кнопка отзывается, но не загорается цветом.
                    .hover(|s| s.bg(t.background))
            })
            .when(!bordered, |this| {
                this.text_color(t.muted_foreground).hover(|s| s.bg(t.accent))
            })
            .child(Icon::empty().path(self.icon).size(self.glyph))
            .when_some(self.on_click, |this, handler| {
                this.on_click(move |event, window, cx| handler(event, window, cx))
            })
    }
}
