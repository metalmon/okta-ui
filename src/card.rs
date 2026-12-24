//! Лист: одинокая карточка по центру окна.
//!
//! В чертеже (`mock-ui.css`, `.solocard`) это экраны, у которых нет ни рейки,
//! ни панели: подключение к машине, первый вход, вход по паролю. Всё окно —
//! одна форма шириной 452, и человеку в этот миг некуда идти, кроме неё.
//!
//! Поэтому орган, а не раздел: [`crate::Shell`] про окно с рейкой, а это
//! окно без неё. Шапка карточки устроена, как шапка панели — заголовок и
//! подзаголовок, — а низ, как низ панели: действие справа.

use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window,
};
use gpui_component::{h_flex, v_flex, ActiveTheme};

#[derive(IntoElement)]
pub struct Card {
    title: SharedString,
    crumb: Option<SharedString>,
    action: Option<crate::Button>,
    second: Option<crate::Button>,
    children: Vec<AnyElement>,
}

impl Card {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            crumb: None,
            action: None,
            second: None,
            children: Vec::new(),
        }
    }

    /// Вторая строка шапки: чем этот лист является.
    pub fn crumb(mut self, crumb: impl Into<SharedString>) -> Self {
        self.crumb = Some(crumb.into());
        self
    }

    /// Действие внизу справа.
    pub fn action(mut self, button: crate::Button) -> Self {
        self.action = Some(button);
        self
    }

    /// Второй путь внизу слева: не отказ, а другая дорога — посмотреть на
    /// образцах, подключиться к другой машине. Отказ здесь был бы ложью: с
    /// листа подключения некуда уйти, кроме как в окно.
    ///
    /// Не стрелка, как в панели: там возвращаются внутрь раздела, а здесь
    /// выбирают между двумя входами, и выбор называют словом.
    pub fn second(mut self, button: crate::Button) -> Self {
        self.second = Some(button);
        self
    }
}

impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Card {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let has_foot = self.action.is_some() || self.second.is_some();

        // Поля снаружи, а не сетка: у высокой формы при центровке сеткой
        // пропадает заголовок, и до него не доскроллить (`mock-ui.css`,
        // `.solobody`).
        div()
            .flex_1()
            .min_h_0()
            .w_full()
            .flex()
            .justify_center()
            .overflow_hidden()
            .px(px(20.))
            .py(px(34.))
            .child(
                v_flex()
                    .w(px(452.))
                    .max_w_full()
                    .my_auto()
                    .px(px(28.))
                    .pt(px(26.))
                    .pb(px(24.))
                    // Скругление — `lg` из файла темы (8), а не своё число:
                    // скруглений в мире два, и оба объявлены там же, где
                    // цвета. Стояло `px(10.)` — третье, ничьё.
                    .rounded(t.radius_lg)
                    .border_1()
                    .border_color(t.border)
                    // Тон карточки — `group_box`, роль под карточку
                    // (`src/theme.rs`, довод о выборе ключа). Стоял `popover`,
                    // то есть тон ПАНЕЛИ: в светлой половине разница почти не
                    // видна, в тёмной это #242120 против #2C2825 — целая
                    // ступень подложки. Орган называется `Card` и обязан быть
                    // карточкой, как и обещает `DESIGN.md`.
                    .bg(t.group_box)
                    .child(
                        div()
                            .text_size(px(22.))
                            .font_weight(crate::theme::weight::HEADING)
                            .child(self.title),
                    )
                    .when_some(self.crumb, |this, crumb| {
                        this.child(
                            div()
                                .pt(px(4.))
                                .text_size(crate::theme::size::NOTE)
                                .text_color(crate::theme::caption(cx))
                                .child(crumb),
                        )
                    })
                    .child(v_flex().pt(px(20.)).gap_3().children(self.children))
                    .when(has_foot, |this| {
                        this.child(
                            h_flex()
                                .w_full()
                                .pt(px(24.))
                                .gap_2()
                                .items_center()
                                .when_some(self.second, |this, button| this.child(button))
                                .child(div().flex_1())
                                .when_some(self.action, |this, button| this.child(button)),
                        )
                    }),
            )
    }
}
