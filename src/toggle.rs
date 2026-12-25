//! Переключатель строкой: слово слева, полоз справа.
//!
//! **Зачем орган.** Полоз в ящике был, но только ВНУТРИ других органов —
//! у чипа и у листа дерева. Отдельной строкой его не было, и окно 1c-connect
//! звало `Switch` набора напрямую (`panel.rs:6113`), то есть одевало его
//! каждый раз заново. Нашлось 25.12.2026, когда считали, чего не хватает.
//!
//! **Полоз рисует [`crate::chip::switch_box`]** — тот же, что у чипа и у
//! листа. Носитель один: полоз, нарисованный в трёх местах по-разному, —
//! это три разных обещания на один и тот же жест.
//!
//! **Слово слева, полоз справа, и наоборот не бывает.** Глаз ищет положение
//! полозьев по одному столбцу у правого края; полоз, поставленный слева,
//! выпадает из этого столбца и находится последним.
//!
//! **Своего состояния орган не держит**: положение ставит приложение, орган
//! отдаёт наружу запрошенное — обратное тому, что стоит сейчас.

use gpui::{
    div, px, App, ElementId, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window,
};
use gpui_component::{h_flex, v_flex};

#[derive(IntoElement)]
pub struct Toggle {
    id: ElementId,
    word: SharedString,
    note: Option<SharedString>,
    on: bool,
    on_switch: Option<crate::chip::SwitchHandler>,
}

impl Toggle {
    pub fn new(id: impl Into<ElementId>, word: impl Into<SharedString>, on: bool) -> Self {
        Self {
            id: id.into(),
            word: word.into(),
            note: None,
            on,
            on_switch: None,
        }
    }

    /// Что означает включённое. Нужно там, где слова мало: «Соединение живо»
    /// не говорит, что при этом можно и чего нельзя.
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Переключили. Орган отдаёт ЗАПРОШЕННОЕ положение — обратное нынешнему,
    /// — и сам ничего не меняет: решает приложение.
    pub fn on_switch(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_switch = Some(std::rc::Rc::new(handler));
        self
    }
}

impl RenderOnce for Toggle {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        debug_assert!(
            self.on_switch.is_some(),
            "переключатель не переключает (`on_switch` не задан): полоз нарисуется живым, нажмётся и останется на месте. Положение, которое нельзя сменить, — это не переключатель, а знак состояния (`Sign`)"
        );

        h_flex()
            .w_full()
            .gap_3()
            .py(px(8.))
            .items_center()
            .justify_between()
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(crate::theme::size::ITEM)
                            .child(self.word),
                    )
                    .children(self.note.map(|note| {
                        div()
                            .text_size(crate::theme::size::NOTE)
                            .text_color(crate::theme::caption(cx))
                            .child(note)
                    })),
            )
            .child(crate::chip::switch_box(
                self.id,
                self.on,
                self.on_switch,
                None,
                false,
                cx,
            ))
    }
}
