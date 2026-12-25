//! Дерево: узел со своими листьями.
//!
//! В чертеже (`mock-ui.css`, `.srv`/`.leaf`) это не отступы с палочками, а
//! два разных ряда. Узел — заголовок с подзаголовком моноширинным: имя
//! службы, порт, число корпусов. Лист — имя прозой, путь моноширинным с
//! обрезкой, число справа. Разница не украшение: по узлу щёлкают, чтобы
//! раскрыть, по листу — чтобы открыть его панель.
//!
//! Раскрытость держит вызывающий, как и у прочих органов набора: иначе
//! дерево помнит своё состояние мимо того, кто им владеет, и после
//! обновления данных раскрывается не то.

use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, ClickEvent, ElementId, InteractiveElement,
    IntoElement, ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled,
    Window,
};
use gpui_component::{h_flex, v_flex, ActiveTheme, Icon};
use std::rc::Rc;

type Handler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Узел: то, что раскрывается.
#[derive(IntoElement)]
pub struct Srv {
    id: ElementId,
    name: SharedString,
    note: Option<SharedString>,
    open: bool,
    children: Vec<AnyElement>,
    on_toggle: Option<Handler>,
}

impl Srv {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            note: None,
            open: false,
            children: Vec::new(),
            on_toggle: None,
        }
    }

    /// Вторая строка узла: чем он является, моноширинным.
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn on_toggle(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_toggle = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for Srv {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Srv {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let line = t.border.opacity(0.6);
        // **Узел, который нельзя свернуть, — это заголовок, а не узел.**
        // Орган рисует шеврон только при `on_toggle`, и зовущий, задавший
        // `open` без него, получал молча НЕ ТО: ряд без стрелки, который не
        // сворачивается, хотя ради сворачивания дерево и выбрано.
        //
        // Поймано на окне 1c-connect 24.12.2026: дерево соединений было
        // собрано органами ящика и выглядело чужим именно поэтому — орган
        // настроили наполовину, а он смолчал.
        //
        // Паника здесь — не то же, что `debug_assert!` на числовом пределе,
        // который ящик отверг у окна: там мерили данные, которые законно
        // меняются, тут — договор зовущего, нарушение которого всегда
        // ошибка. Тем же приёмом ронялись `Dialog` без `on_close` и
        // `Chrome::standard` с погашенным разворотом.
        debug_assert!(
            self.on_toggle.is_some(),
            "у узла дерева нет on_toggle: он нарисуется без шеврона и не свернётся, хотя ради сворачивания дерево и выбрано. Нужен неподвижный заголовок — это не `Srv`"
        );
        let open = self.open;
        // Стрелка обещает, что нажатие что-то откроет. Узлу без обработчика
        // обещать нечем, и стрелки у него нет — то же правило, что у чипа.
        let acts = self.on_toggle.is_some();

        v_flex()
            .w_full()
            .mb(px(2.))
            .border_t_1()
            .border_color(line)
            // Раскрытый узел уходит на подложку окна: закрытый читается
            // карточкой в перечне, раскрытый — заголовком над своими листьями.
            .when(!open, |this| this.bg(t.group_box))
            .child(
                h_flex()
                    .id(self.id)
                    .w_full()
                    .gap(px(11.))
                    .px(px(10.))
                    .py(px(8.))
                    .items_center()
                    .when(acts, |this| {
                        this.cursor_pointer()
                            .tab_index(0)
                            .hover(|s| s.bg(t.list_hover))
                            .focus_visible(|s| s.bg(t.list_hover))
                    })
                    .when(acts, |this| {
                        this.child(
                            Icon::empty()
                                .path(if open {
                                    "icons/chevron-down.svg"
                                } else {
                                    "icons/chevron-right.svg"
                                })
                                .size(px(14.)),
                        )
                    })
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .text_size(crate::theme::size::TITLE)
                                    .font_weight(crate::theme::weight::NAME)
                                    .child(self.name),
                            )
                            .when_some(self.note, |this, note| {
                                this.child(
                                    div()
                                        .font_family(crate::theme::MONO)
                                        .text_size(crate::theme::size::NOTE)
                                        .text_color(crate::theme::caption(cx))
                                        .child(note),
                                )
                            }),
                    )
                    .when_some(self.on_toggle, |this, handler| {
                        this.on_click(move |e, window, cx| handler(e, window, cx))
                    }),
            )
            .when(open, |this| {
                this.child(v_flex().w_full().border_t_1().border_color(line).children(
                    self.children,
                ))
            })
    }
}

/// Лист: то, что открывает свою панель.
#[derive(IntoElement)]
pub struct Leaf {
    id: ElementId,
    name: SharedString,
    note: Option<SharedString>,
    value: Option<SharedString>,
    /// Положение дел: см. [`crate::Mark`]. Отметка и свич — ДВА РАЗНЫХ факта
    /// (решение владельца 23.12.2026): свич несёт решение человека, отметка —
    /// положение дел. Включённое, но сломанное соединение: свич включён,
    /// отметка `!`.
    mark: crate::Mark,
    switch: Option<bool>,
    on_switch: Option<crate::chip::SwitchHandler>,
    current: bool,
    on_click: Option<Handler>,
}

impl Leaf {
    pub fn new(id: impl Into<ElementId>, name: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            note: None,
            value: None,
            mark: crate::Mark::None,
            switch: None,
            on_switch: None,
            current: false,
            on_click: None,
        }
    }

    /// Положение дел у листа — тем же знаком, что у чипа.
    pub fn mark(mut self, mark: crate::Mark) -> Self {
        self.mark = mark;
        self
    }

    /// Положение полоза. Ставит его ЗОВУЩИЙ: орган сам себя не переключает,
    /// договор тот же, что у [`crate::Chip::switch`].
    pub fn switch(mut self, on: bool) -> Self {
        self.switch = Some(on);
        self
    }

    /// Нажали на полоз. Орган сообщает, каким положение СТАНЕТ, а ставит его
    /// зовущий — через [`Self::switch`].
    pub fn on_switch(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_switch = Some(Rc::new(handler));
        self
    }

    /// Путь или адрес: моноширинным, с обрезкой — его сверяют глазами, но
    /// переносить не дают, иначе ряд перестаёт быть рядом.
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Число справа. Моноширинное и табличное: столбец чисел читают столбцом.
    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Лист, чья панель открыта.
    pub fn current(mut self, current: bool) -> Self {
        self.current = current;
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

impl RenderOnce for Leaf {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        // **Орган берут целиком.** Поле задано, обработчика нет — и орган
        // молча рисует то, что человек примет за работающее. Разряд закрыт
        // по всему ящику 25.12.2026, после того как владелец увидел на живом
        // экране дерево с узлами, которые не сворачиваются, и панель, которую
        // нечем закрыть. Ни пробы, ни ревью кода такого не видят: в коде всё
        // на месте, зов есть, поля заданы — просто не все.
        //
        // В выпускной сборке проверки нет: это нарушение договора зовущего,
        // которое всегда ошибка, а не мера данных.
        debug_assert!(
            self.on_click.is_some(),
            "у листа дерева нет on_click: он нарисуется с рукой, подсветкой и фокусом, а нажиматься не будет"
        );
        debug_assert!(
            self.switch.is_none() || self.on_switch.is_some(),
            "у листа есть switch, но нет on_switch: полоз нарисуется и не переключится, а свич — решение человека"
        );
        let t = cx.theme();
        let switch_id = ElementId::from((self.id.clone(), "switch"));

        h_flex()
            .id(self.id)
            .w_full()
            .gap(px(11.))
            .py(px(6.))
            .pr(px(10.))
            // Отступ слева по чертежу: лист встаёт под текстом своего узла, а
            // не под его стрелкой.
            .pl(px(31.))
            .items_center()
            .border_b_1()
            .border_color(t.border.opacity(0.6))
            .cursor_pointer()
            .tab_index(0)
            .when(self.current, |this| this.bg(t.accent))
            .hover(|s| s.bg(t.list_hover))
            .focus_visible(|s| s.bg(t.list_hover))
            // Отметка и полоз рисуются ОБЩИМИ носителями, теми же, что у
            // чипа: вид у них один, и вторая его запись разошлась бы с
            // первой при первой же правке.
            .child(crate::chip::mark_box(self.mark, cx))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(div().text_size(crate::theme::size::ITEM).child(self.name))
                    .when_some(self.note, |this, note| {
                        this.child(
                            div()
                                .font_family(crate::theme::MONO)
                                .text_size(crate::theme::size::LABEL)
                                .text_color(crate::theme::caption(cx))
                                .overflow_hidden()
                                .text_ellipsis()
                                .child(note),
                        )
                    }),
            )
            .when_some(self.value, |this, value| {
                this.child(
                    div()
                        .flex_shrink_0()
                        .font_family(crate::theme::MONO)
                        .text_size(crate::theme::size::NOTE)
                        .text_color(crate::theme::caption(cx))
                        .child(value),
                )
            })
            .when_some(self.switch, |this, on| {
                this.child(crate::chip::switch_box(
                    switch_id,
                    on,
                    self.on_switch,
                    None,
                    false,
                    cx,
                ))
            })
            .when_some(self.on_click, |this, handler| {
                this.on_click(move |e, window, cx| handler(e, window, cx))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_leaf_has_no_switch_until_asked() {
        assert!(
            Leaf::new("l", "Бухгалтерия").switch.is_none(),
            "лист без свича не рисует полоза вовсе: пустой полоз обещал бы выключатель, которого нет"
        );
    }

    #[test]
    fn the_leaf_switch_keeps_what_it_was_given() {
        assert_eq!(
            Leaf::new("l", "Бухгалтерия").switch(true).switch,
            Some(true),
            "орган рисует то, что дали, и сам себя не переключает"
        );
        assert_eq!(
            Leaf::new("l", "Бухгалтерия").switch(false).switch,
            Some(false),
            "выключенный полоз — тоже заданное положение, а не отсутствие свича"
        );
    }

    #[test]
    fn a_leaf_has_no_mark_until_asked() {
        assert_eq!(
            Leaf::new("l", "Бухгалтерия").mark,
            crate::Mark::None,
            "лист без отметки — перечисление, а не приговор"
        );
    }
}
