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
use gpui_component::{h_flex, v_flex, ActiveTheme};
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

    /// Знак внутри отметки.
    ///
    /// Галочки в словаре нет намеренно: `U+2713` отсутствует и в Golos Text, и в
    /// JetBrains Mono, которые окно везёт с собой. Пришла бы она из системного
    /// запасного шрифта — чужими метриками в кружке 16 px, а на машине без него
    /// не пришла бы вовсе. «Сделано» рисуется заливкой, без знака.
    fn sign(self) -> &'static str {
        match self {
            Mark::None | Mark::Ok => "",
            Mark::Warn | Mark::Bad => "!",
            Mark::Busy => "…",
            Mark::Off => "–",
        }
    }

    /// Беда заливается цветом целиком, предупреждение — подложкой.
    ///
    /// Цвета `warn` и `bad` по RDP со сжатием и при дальтонизме сходятся в одно
    /// коричневое пятно. Светлота — признак, который переживает и то, и другое.
    fn solid(self) -> bool {
        matches!(self, Mark::Bad | Mark::Ok)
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
            .gap_3()
            .px_3()
            .py(px(7.))
            .rounded(t.radius)
            .border_1()
            // Рамка стоит всегда: у невыбранного она прозрачная, иначе выбор
            // сдвигал бы строку на пиксель.
            .border_color(if self.current {
                t.border
            } else {
                transparent_white()
            })
            .when(self.current, |this| this.bg(t.accent))
            .when(clickable, |this| {
                this.cursor_pointer().hover(|s| s.bg(t.accent))
            })
            .when_some(mark_color, |this, color| {
                let solid = self.mark.solid();
                this.child(
                    div()
                        .flex_shrink_0()
                        .size(px(16.))
                        .rounded_full()
                        .bg(if solid { color } else { color.opacity(0.16) })
                        .text_color(if solid { t.background } else { color })
                        .text_size(px(11.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(self.mark.sign()),
                )
            })
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.))
                    // Межстрочный рост задаётся явно: по умолчанию он в полтора
                    // кегля, и строка в чертеже 56 px вырастает до 74.
                    .child(
                        div()
                            .text_size(crate::theme::TITLE)
                            .line_height(px(20.))
                            .child(self.title),
                    )
                    .when_some(self.note, |this, note| {
                        this.child(
                            div()
                                .text_size(crate::theme::NOTE)
                                .line_height(px(17.))
                                .text_color(t.muted_foreground)
                                .child(note),
                        )
                    }),
            )
            .when(self.chevron, |this| {
                this.child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(13.))
                        .text_color(t.muted_foreground)
                        .child("›"),
                )
            })
            .when_some(self.on_click, |this, handler| {
                this.on_click(move |event, window, cx| handler(event, window, cx))
            })
    }
}
