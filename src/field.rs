//! Поле ввода с подписью — то, из чего собирают форму.
//!
//! **Зачем орган.** Формы в ящике не было вовсе: витрина собирала подпись и
//! поле двумя своими частными функциями (`label`, `field`), и каждый, кто
//! смотрел на неё как на образец, переписывал их у себя. Окно 1c-connect так
//! и сделало — не по своеволию, а потому что брать было нечего. Нашлось
//! 25.12.2026, когда владелец спросил, почему форма нарисована заново.
//!
//! **Подпись стоит НАД полем** (закон окна, `interface-blocks.md`): слева от
//! поля она съедает ширину у значения, а в окне 680 точек значению ширины и
//! так мало.
//!
//! **Фокус говорит подчёркиванием, а не свечением рамки.** Рамка-свечение у
//! набора в этом окне чужая: она загорается и тянет взгляд к себе. Подчёрк
//! говорит «каретка здесь» и молчит в остальное время. Приём взят у витрины,
//! где он и был выверен, а не придуман заново.
//!
//! **Кнопка у поля — слитная, и это одна из двух законных форм** (закон окна:
//! либо значок вплотную справа от поля, либо кнопка во всю ширину отдельной
//! строкой; третьей нет). Витрина до 0.9.0 собирала третью — кнопку со
//! словом рядом с полем через зазор, — и собирала её в образце.

use gpui::{
    div, prelude::FluentBuilder, Focusable, px, App, Entity, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window,
};
use gpui_component::{
    h_flex,
    input::{Input, InputState},
    v_flex, ActiveTheme,
};

#[derive(IntoElement)]
pub struct Field {
    label: SharedString,
    state: Entity<InputState>,
    /// Моноширинным — путь, ключ, число. Проза — обычным начертанием.
    mono: bool,
    /// Слитная кнопка справа от поля: «выбрать папку», «скопировать».
    action: Option<crate::IconButton>,
}

impl Field {
    pub fn new(label: impl Into<SharedString>, state: &Entity<InputState>) -> Self {
        Self {
            label: label.into(),
            state: state.clone(),
            mono: false,
            action: None,
        }
    }

    /// Моноширинное начертание: путь, ключ, порт. Для прозы не годится.
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// Слитная кнопка справа — первая из двух законных форм кнопки у поля.
    ///
    /// Подсказка у неё обязательна: своего слова у значка нет, и кнопка со
    /// значком называется только подсказкой (см. [`crate::IconButton`]).
    pub fn action(mut self, action: crate::IconButton) -> Self {
        self.action = Some(action);
        self
    }
}

impl RenderOnce for Field {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let focused = self.state.read(cx).focus_handle(cx).is_focused(window);

        v_flex()
            .w_full()
            .child(
                div()
                    .pb(px(4.))
                    .text_size(crate::theme::size::LABEL)
                    .text_color(t.muted_foreground)
                    .child(self.label),
            )
            .child(
                h_flex()
                    .w_full()
                    .items_center()
                    // Поле и его кнопка — одна коробка: подчёркивание идёт
                    // под обоими, иначе кнопка выглядит отдельным предметом,
                    // прилепленным сбоку.
                    .border_b_2()
                    .border_color(if focused {
                        t.ring
                    } else {
                        gpui::transparent_white()
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .when(self.mono, |this| this.font_family(crate::theme::MONO))
                            .child(Input::new(&self.state).appearance(false)),
                    )
                    .children(self.action),
            )
    }
}
