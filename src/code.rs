//! Готовый текст, который переносят к себе.
//!
//! Не «пример» и не «описание»: задание сбора, строка проверки, кусок чужой
//! настройки — то, что человек копирует целиком и кладёт в свою систему.
//! Поэтому рядом кнопка копирования, а переносы строк сохраняются как есть:
//! настройка, собранная из обрывков на экране, не работает.

use gpui::{
    div, px, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
};
use gpui_component::{h_flex, v_flex, ActiveTheme};

#[derive(IntoElement)]
pub struct Code {
    id: gpui::ElementId,
    text: SharedString,
}

impl Code {
    pub fn new(id: impl Into<gpui::ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
        }
    }
}

impl RenderOnce for Code {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let whole = self.text.clone();

        v_flex()
            .w_full()
            .gap(px(6.))
            .child(
                div()
                    .w_full()
                    .px(px(13.))
                    .py(px(10.))
                    .rounded(t.radius_lg)
                    .border_1()
                    .border_color(t.border.opacity(0.6))
                    .bg(crate::theme::card())
                    .font_family(crate::theme::MONO)
                    .text_size(crate::theme::size::NOTE)
                    .text_color(t.foreground)
                    .line_height(px(19.))
                    .child(self.text),
            )
            .child(
                h_flex().child(
                    crate::Button::new(self.id, "Скопировать").on_click(move |_, _, cx| {
                        cx.write_to_clipboard(gpui::ClipboardItem::new_string(whole.to_string()));
                    }),
                ),
            )
    }
}
