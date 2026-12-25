//! Чип: отметка, заголовок, подзаголовок и стрелка.
//!
//! Строка состояния, которая открывает панель. В gpui-component такого органа
//! нет: `list` даёт перечень, `group_box` — рамку, а здесь нужен приговор со
//! знаком слева, который видно в столбце из пятнадцати штук.
//!
//! Отметка — обещание беды, и ящик за её повод не отвечает: `Mark` только
//! рисует. Повод остаётся на том, кто ставит чип.

use gpui::{
    div, prelude::FluentBuilder, px, transparent_white, App, ClickEvent, ElementId, Hsla,
    InteractiveElement, IntoElement, ParentElement, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, Window,
};
use gpui_component::{h_flex, v_flex, ActiveTheme, Icon};
use std::rc::Rc;

/// `crate::Handler` сюда не годится — он под `&ClickEvent`, а свичу нужно
/// отдать `&bool`. Свой алиас, как у `panel.rs`/`tree.rs`: без него поле
/// на `Chip` даёт `clippy::type_complexity`.
///
/// Виден всему ящику: полоз рисуют и чип, и лист дерева, и носитель у него
/// один ([`switch_box`]) — значит и тип обработчика обязан быть один.
pub(crate) type SwitchHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// Знак слева. Без отметки — обычная запись, перечисление.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    #[default]
    None,
    Ok,
    Warn,
    Bad,
    /// Работа идёт: отметка занята делом, а не бедой.
    Busy,
    /// Неприменимо на этой машине — не беда и не успех.
    Off,
}

impl Mark {
    fn color(self, cx: &App) -> Option<Hsla> {
        let t = cx.theme();
        match self {
            Mark::None => None,
            Mark::Ok => Some(t.success),
            Mark::Warn => Some(t.warning),
            Mark::Bad => Some(t.danger),
            Mark::Busy => Some(t.info),
            Mark::Off => Some(crate::theme::caption(cx)),
        }
    }

    /// Знак отметки.
    ///
    /// В чертеже это **голые знаки**, а не значки в кружках: `!` у внимания,
    /// `–` у неприменимого, `…` у идущей работы. Все три есть в Golos Text,
    /// и рисовать их значком незачем.
    ///
    /// Исключение одно — галочка: `U+2713` нет ни в Golos, ни в JetBrains
    /// Mono. В браузере её подставлял системный шрифт, в окне подставлять
    /// нечего, поэтому она приходит значком lucide.
    fn glyph(self) -> Option<&'static str> {
        match self {
            Mark::None | Mark::Ok => None,
            Mark::Warn | Mark::Bad => Some("!"),
            Mark::Busy => Some("…"),
            Mark::Off => Some("–"),
        }
    }

    fn icon(self) -> Option<&'static str> {
        matches!(self, Mark::Ok).then_some("icons/check.svg")
    }
}

/// Коробка отметки: один носитель на все органы, что её рисуют.
///
/// Стоит ВСЕГДА, даже пустая. Без неё запись без отметки съезжала влево на
/// 27 px, и в перечне, где часть записей — приговор, а часть просто запись,
/// левый край плясал.
///
/// Знак без подложки: в чертеже отметка — тонкая галочка, а не светофор.
/// Цвет здесь только оттенок знака; говорит знак.
pub(crate) fn mark_box(mark: Mark, cx: &App) -> impl IntoElement {
    let color = mark.color(cx);
    div()
        .flex_shrink_0()
        .size(crate::theme::height::GLYPH)
        .flex()
        .items_center()
        .justify_center()
        .text_size(crate::theme::size::MARK)
        .when_some(color, |this, color| this.text_color(color))
        .when_some(mark.glyph(), |this, glyph| this.child(glyph))
        .when_some(mark.icon(), |this, path| {
            this.child(Icon::empty().path(path).size(crate::theme::size::MARK))
        })
}

/// Полоз: один носитель на все органы, что его рисуют.
///
/// Своего состояния не держит, рисует то, что дали, а нажатие отдаёт наружу —
/// положение ставит зовущий. Нажатие выше не уходит: оно иначе открыло бы
/// панель тем же жестом, что переключает связь, — два ответа на один жест.
///
/// `hint` — что это за полоз и почему его сейчас нельзя: подсказка стоит у
/// него ВСЕГДА, и запертый полоз без неё — молчание вместо причины.
/// `locked` запирает: нажатие не доходит, вид приглушён.
pub(crate) fn switch_box(
    id: ElementId,
    on: bool,
    on_switch: Option<SwitchHandler>,
    hint: Option<SharedString>,
    locked: bool,
    cx: &App,
) -> impl IntoElement {
    let t = cx.theme();
    div()
        .id(id)
        .flex_shrink_0()
        .w(crate::theme::height::SWITCH_W)
        .h(crate::theme::height::SWITCH_H)
        .rounded_full()
        .p(crate::theme::height::SWITCH_PAD)
        .flex()
        .items_center()
        // Запертый приглушён целиком, а не только неподвижен: иначе
        // единственное, чем он отличается от рабочего, — это молчание в ответ
        // на нажатие.
        .when(locked, |s| s.opacity(0.5))
        .when(on, |s| s.bg(t.slider_bar).justify_end())
        .when(!on, |s| s.bg(t.border).justify_start())
        .when_some(hint, |this, text| {
            this.tooltip(move |window, cx| {
                gpui_component::tooltip::Tooltip::new(text.clone()).build(window, cx)
            })
        })
        .when_some(on_switch.filter(|_| !locked), |this, handler| {
            this.cursor_pointer().on_click(move |_, window, cx| {
                cx.stop_propagation();
                handler(&!on, window, cx);
            })
        })
        .child(
            div()
                .size(crate::theme::height::SWITCH_THUMB)
                .rounded_full()
                .bg(t.slider_thumb),
        )
}

#[derive(IntoElement)]
pub struct Chip {
    id: ElementId,
    mark: Mark,
    title: SharedString,
    note: Option<SharedString>,
    chevron: bool,
    current: bool,
    on_click: Option<crate::Handler>,
    action: Option<crate::Button>,
    switch: Option<bool>,
    on_switch: Option<SwitchHandler>,
    /// Что это за полоз и почему его сейчас нельзя: см. [`Chip::switch_hint`].
    switch_hint: Option<SharedString>,
    /// Полоз заперт: см. [`Chip::switch_locked`].
    switch_locked: bool,
}

impl Chip {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            mark: Mark::None,
            title: title.into(),
            note: None,
            chevron: false,
            current: false,
            on_click: None,
            action: None,
            switch: None,
            on_switch: None,
            switch_hint: None,
            switch_locked: false,
        }
    }

    pub fn mark(mut self, mark: Mark) -> Self {
        self.mark = mark;
        self
    }

    /// Вторая строка: величина или причина, а не повтор заголовка.
    pub fn note(mut self, note: impl Into<SharedString>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// Стрелка ставится там, где чип открывает панель, и только там.
    ///
    /// Просить её мало: у чипа, который не нажимают, стрелки не будет, даже
    /// если позвать этот отвес. Стрелка — обещание панели, и давать его там,
    /// где нажимать нечего, значит врать жестом.
    pub fn chevron(mut self, chevron: bool) -> Self {
        self.chevron = chevron;
        self
    }

    /// Чип, чья панель открыта.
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

    /// Одно действие в самой строке — перед полозом.
    ///
    /// Для дела, которое относится к ЭТОЙ записи и имеет смысл ровно сейчас:
    /// «Прервать» у идущей операции. Не для «Открыть» и не для «Настроить» —
    /// их место в панели, которую чип и открывает.
    ///
    /// Кнопка берётся органом ([`crate::Button`]), а не любым видом: своя
    /// сборка «текст в рамке» рядом с настоящей кнопкой — ровно тот разнобой,
    /// ради которого ящик и заведён. Слот один: два действия в строке — это
    /// уже панель.
    pub fn action(mut self, action: crate::Button) -> Self {
        self.action = Some(action);
        self
    }

    /// Положение полоза. Приложение решает, что на нём стоит, — чип только
    /// рисует положение, которое ему дали. Своего состояния он не держит и
    /// сам себя не переключает: это значило бы решать за приложение.
    pub fn switch(mut self, on: bool) -> Self {
        self.switch = Some(on);
        self
    }

    /// Нажатие на полоз. Отдаёт запрошенное положение — обратное тому, что
    /// сейчас нарисовано, — а ставит его уже вызывающий, через [`Self::switch`]
    /// при следующей перерисовке.
    pub fn on_switch(
        mut self,
        handler: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_switch = Some(Rc::new(handler));
        self
    }

    /// Что это за полоз — и, если он заперт, почему.
    ///
    /// Подпись у полоза одна — положение, — и она не говорит, чем он
    /// управляет. Подсказка говорит: «Доступ к 1С», «Нельзя включить: не
    /// указана база». Запертому она обязательна (см.
    /// [`Self::switch_locked`]): молчание в ответ на нажатие человек читает
    /// как поломку.
    pub fn switch_hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.switch_hint = Some(hint.into());
        self
    }

    /// Полоз заперт: нажатие не доходит, вид приглушён.
    ///
    /// Для временного запрета — идёт операция, включать нечего, — а не для
    /// «этого нельзя никогда»: то, чего нельзя никогда, полозом не рисуют.
    /// Причина обязана стоять в [`Self::switch_hint`], и орган за этим следит
    /// сам.
    pub fn switch_locked(mut self, locked: bool) -> Self {
        self.switch_locked = locked;
        self
    }

    /// Шеврон рисуется, только когда его попросили, чип нажимаем и свича нет.
    /// Одна мера на показ и на пробу: отрисовка зовёт её же, а не повторяет
    /// условие отдельно.
    fn shows_chevron(&self) -> bool {
        self.chevron && self.on_click.is_some() && self.switch.is_none()
    }
}

impl RenderOnce for Chip {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        // **Орган берут целиком** — см. тот же довод у `Leaf` в `tree.rs`:
        // поле задано, обработчика нет, и орган молча рисует то, что человек
        // примет за работающее. В выпускной сборке проверки нет.
        debug_assert!(
            self.switch.is_none() || self.on_switch.is_some(),
            "у чипа есть switch, но нет on_switch: полоз нарисуется и не переключится, а свич — решение человека"
        );
        debug_assert!(
            !self.switch_locked || self.switch_hint.is_some(),
            "полоз заперт, но причина не названа (`switch_hint` пуст): человек нажмёт, ничего не случится, и поломкой он сочтёт программу"
        );
        let t = cx.theme();
        let clickable = self.on_click.is_some();
        let shows_chevron = self.shows_chevron();
        let on_switch = self.on_switch.clone();
        // Клон нужен до того, как `.id(self.id)` заберёт оригинал: своего
        // идентификатора у полоза иначе не было бы, и два чипа в списке
        // дали бы одинаковый — тот же приём, что у `IconButton`.
        let switch_id = ElementId::from((self.id.clone(), "switch"));

        h_flex()
            .id(self.id)
            .w_full()
            // Числа из чертежа: поля 7/10, зазор 11 (`spec-tokens.md`).
            .gap(px(11.))
            .px(px(10.))
            .py(px(7.))
            .rounded(t.radius)
            // Рамка стоит всегда и прозрачна: её цвет занимает фокус, а
            // выбранный говорит подложкой. Своя рамка у выбранного вставала
            // рядом с волосяной линией группы, и чип читался обведённым
            // дважды.
            .border_1()
            .border_color(transparent_white())
            .when(self.current, |this| this.bg(t.accent))
            .when(clickable, |this| {
                // Нажимают и с клавиатуры: Tab доводит, рамка показывает где.
                this.cursor_pointer()
                    .tab_index(0)
                    .hover(|s| s.bg(t.accent))
                    .focus_visible(|s| s.border_color(t.ring))
            })
            // Коробка отметки стоит всегда, даже пустая: см. [`mark_box`].
            .child(mark_box(self.mark, cx)
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    // Подзаголовок отбит на 2 — так в чертеже.
                    .gap(px(2.))
                    // Межстрочный рост задаётся явно: по умолчанию он в полтора
                    // кегля, и строка в чертеже 56 px вырастает до 74.
                    .child(
                        div()
                            .text_size(crate::theme::size::TITLE)
                            .font_weight(crate::theme::weight::NAME)
                            .line_height(px(19.))
                            .child(self.title),
                    )
                    .when_some(self.note, |this, note| {
                        this.child(
                            div()
                                .text_size(crate::theme::size::NOTE)
                                .line_height(px(17.))
                                .text_color(crate::theme::caption(cx))
                                .child(note),
                        )
                    }),
            )
            // Действие записи — перед полозом и стрелкой: оно относится к
            // строке, а не ведёт с неё.
            .when_some(self.action, |this, action| {
                this.child(div().flex_shrink_0().child(action))
            })
            // Стрелка только у нажимаемого и без свича: см. [`Chip::shows_chevron`].
            .when(shows_chevron, |this| {
                this.child(
                    div()
                        .flex_shrink_0()
                        .size(crate::theme::height::GLYPH_BOX)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(crate::theme::caption(cx))
                        .child(
                            Icon::empty()
                                .path("icons/chevron-right.svg")
                                .size(crate::theme::height::GLYPH),
                        ),
                )
            })
            // Полоз: своего состояния не держит, рисует то, что дали
            // (`switch`), а нажатие отдаёт наружу (`on_switch`) — приложение
            // решает, ставить ли новое положение.
            .when_some(self.switch, |this, on| {
                this.child(switch_box(
                    switch_id,
                    on,
                    on_switch,
                    self.switch_hint,
                    self.switch_locked,
                    cx,
                ))
            })
            .when_some(self.on_click, |this, handler| {
                this.on_click(move |event, window, cx| handler(event, window, cx))
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chip_has_no_switch_until_asked() {
        assert!(Chip::new("c", "Бухгалтерия").switch.is_none());
    }

    #[test]
    fn the_switch_keeps_what_it_was_given() {
        assert_eq!(Chip::new("c", "Бухгалтерия").switch(true).switch, Some(true));
        assert_eq!(Chip::new("c", "Бухгалтерия").switch(false).switch, Some(false));
    }

    #[test]
    fn the_switch_and_the_chevron_do_not_share_the_right_edge() {
        let without = Chip::new("c", "Бухгалтерия").chevron(true).on_click(|_, _, _| {});
        assert!(
            without.shows_chevron(),
            "без свича шеврон рисуется — иначе проба ничего не проверяет"
        );
        let with_switch = Chip::new("c", "Бухгалтерия")
            .chevron(true)
            .on_click(|_, _, _| {})
            .switch(true);
        assert!(!with_switch.shows_chevron(), "место справа занял свич");
    }
}
