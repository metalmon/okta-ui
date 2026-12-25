//! Прокручиваемое место: полоса стоит в поле, а не на значениях.
//!
//! **Зачем орган, если прокрутку умеет набор.** Умеет — и мы её берём
//! (`overflow_y_scrollbar`), а одеваем через `ScrollbarTheme` в
//! [`crate::theme`]: это поведение, которого своими руками честно не
//! написать. Орган заводится не ради полосы, а ради РАСКЛАДКИ вокруг неё,
//! которая не очевидна и которую [`crate::Shell`] уже один раз вывел:
//!
//! - **`min_h_0` обязателен.** Без него прокручиваемое место растёт под
//!   содержимое, упирается в край окна и не прокручивается вовсе: у flex-колонки
//!   наименьший рост по умолчанию равен содержимому.
//! - **Полоса выносится в правое поле**: место вынесено отрицательным
//!   отступом и возвращено внутренним. Иначе полоса ложится поверх значений,
//!   и последние знаки строк уходят под неё.
//!
//! Окно 1c-connect держит четыре таких места и собирает эту раскладку заново
//! в каждом. Нашлось 25.12.2026, когда считали, чего в ящике нет.
//!
//! **Своей высоты у органа нет.** Он занимает, сколько дал родитель
//! (`flex_1`), и прокручивает то, что в него не влезло. Прокрутка в коробке
//! фиксированной высоты — дело зовущего: он эту высоту и назначает.

use gpui::{
    div, prelude::FluentBuilder, App, ElementId, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, Styled, Window,
};
use gpui_component::scroll::ScrollableElement;

/// Ширина правого поля, в которое уходит полоса. Та же, что у колонки
/// [`crate::Shell`]: полоса в разных местах окна не должна стоять на разном
/// расстоянии от края.
pub const GUTTER: f32 = 32.;

#[derive(IntoElement)]
pub struct Scroll {
    id: ElementId,
    inner: Vec<gpui::AnyElement>,
    /// Отводить ли полосе поле. Без него полоса ляжет поверх значений — но
    /// там, где поле уже есть у родителя, второе было бы лишним.
    gutter: bool,
}

impl Scroll {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            inner: Vec::new(),
            gutter: true,
        }
    }

    /// Поля полосе не отводить: его уже дал родитель.
    ///
    /// Нужно там, где прокручиваемое место лежит внутри коробки, у которой
    /// своё правое поле — иначе отступы складываются и содержимое уезжает от
    /// края вдвое дальше соседей.
    pub fn flush(mut self) -> Self {
        self.gutter = false;
        self
    }
}

impl ParentElement for Scroll {
    fn extend(&mut self, elements: impl IntoIterator<Item = gpui::AnyElement>) {
        self.inner.extend(elements);
    }
}

impl RenderOnce for Scroll {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let gutter = self.gutter;
        div()
            .flex_1()
            // Без этого прокрутки не будет вовсе: см. докстроку модуля.
            .min_h_0()
            .when(gutter, |this| this.mr(gpui::px(-GUTTER)))
            .child(
                div()
                    .id(self.id)
                    .size_full()
                    .when(gutter, |this| this.pr(gpui::px(GUTTER)))
                    .children(self.inner)
                    .overflow_y_scrollbar(),
            )
    }
}
