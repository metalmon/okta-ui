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

/// Знак слева. Без отметки — обычная запись, перечисление.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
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
            Mark::Off => Some(t.muted_foreground),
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

#[derive(IntoElement)]
pub struct Chip {
    id: ElementId,
    mark: Mark,
    title: SharedString,
    note: Option<SharedString>,
    chevron: bool,
    current: bool,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>>,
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
}

impl RenderOnce for Chip {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let mark_color = self.mark.color(cx);
        let clickable = self.on_click.is_some();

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
                    .focus(|s| s.border_color(crate::theme::ring()))
            })
            // Коробка отметки стоит всегда, даже пустая. Без неё запись без
            // отметки съезжала влево на 27 px, и в перечне, где часть записей
            // приговор, а часть просто запись, левый край плясал.
            .child(
                div()
                    .flex_shrink_0()
                    .size(crate::theme::height::GLYPH)
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(crate::theme::size::MARK)
                    // Знак без подложки: в чертеже отметка — тонкая галочка, а
                    // не светофор. Цвет здесь только оттенок знака; говорит
                    // знак.
                    .when_some(mark_color, |this, color| this.text_color(color))
                    .when_some(self.mark.glyph(), |this, glyph| this.child(glyph))
                    .when_some(self.mark.icon(), |this, path| {
                        this.child(Icon::empty().path(path).size(crate::theme::size::MARK))
                    }),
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
                                .text_color(t.muted_foreground)
                                .child(note),
                        )
                    }),
            )
            // Стрелка только у нажимаемого: см. [`Chip::chevron`].
            .when(self.chevron && clickable, |this| {
                this.child(
                    div()
                        .flex_shrink_0()
                        .size(crate::theme::height::GLYPH_BOX)
                        .flex()
                        .items_center()
                        .justify_center()
                        .text_color(t.muted_foreground)
                        .child(
                            Icon::empty()
                                .path("icons/chevron-right.svg")
                                .size(crate::theme::height::GLYPH),
                        ),
                )
            })
            .when_some(self.on_click, |this, handler| {
                this.on_click(move |event, window, cx| handler(event, window, cx))
            })
    }
}
