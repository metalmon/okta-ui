//! Выбор одного из нескольких: коробка со значением и шевроном.
//!
//! В чертеже (`mock-ui.css`, `.sel`) это `select`: рост 33, поля слева 10 и
//! справа 30 под шеврон, рамка `line`, подложка карточки, скругление 4,
//! кегль 13,5. Шеврон приглушён и нажатий не ловит — нажимают саму коробку.
//!
//! Орган рисует **только коробку**. Список за ней — дело [`crate::Menu`]: у
//! него уже есть всплывание, отметка текущего и закрытие по выбору, и второй
//! такой же нам не нужен.
//!
//! Отличие от кнопки: кнопка делает, а это показывает выбранное. Поэтому
//! подложка карточки, а не кнопки, и рамка тонкая.

use gpui::{
    div, px, App, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
};
use gpui_component::{h_flex, ActiveTheme, Icon};

/// Наименьшая ширина коробки: из чертежа (`.grp .sel`), чтобы слово не
/// прыгало при смене выбранного.
const MIN_WIDTH: f32 = 210.;

#[derive(IntoElement)]
pub struct Sel {
    label: SharedString,
    /// Открыт ли список за коробкой. Ставит сам [`crate::Menu`]: коробка об
    /// этом не знает и знать не должна.
    open: bool,
}

impl Sel {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            open: false,
        }
    }
}

/// Пока список открыт, коробка держит рамку потемнее — иначе не видно, что
/// всплывшее принадлежит именно ей.
impl gpui_component::Selectable for Sel {
    fn selected(mut self, selected: bool) -> Self {
        self.open = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.open
    }
}

impl RenderOnce for Sel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let dim: Hsla = t.muted_foreground;

        h_flex()
            .h(crate::theme::height::CONTROL)
            .min_w(px(MIN_WIDTH))
            .pl(px(10.))
            .pr(px(11.))
            .gap_2()
            .items_center()
            .justify_between()
            .rounded(t.radius)
            .border_1()
            .border_color(if self.open { crate::theme::ring() } else { t.border })
            .bg(crate::theme::card())
            .text_size(crate::theme::size::ITEM)
            .text_color(t.foreground)
            .child(div().flex_1().child(self.label))
            .child(
                Icon::empty()
                    .path("icons/chevron-down.svg")
                    .size(px(14.))
                    .text_color(dim),
            )
    }
}
