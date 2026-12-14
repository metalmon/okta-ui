//! Плотная строка: имя слева, значение справа.
//!
//! Самый частый орган чертежа — 289 применений. Отличается от чипа назначением,
//! и разница эта не украшательство: **чип нажимают, строку читают**
//! (`spec-gpui-screens.md`: «строки-чипы там, где в них тыкают; плотный блок с
//! разделителями там, где их читают. Разница между чипом и строкой кодирует,
//! кликабельно ли»).
//!
//! Значение — моноширинным с табличными цифрами: столбец чисел должен
//! читаться столбцом, а не рябить.

use gpui::{
    div, prelude::FluentBuilder, px, App, IntoElement, ParentElement, RenderOnce, SharedString,
    Styled, Window,
};
use gpui_component::{h_flex, v_flex, ActiveTheme};

/// Одна строка: что и сколько.
#[derive(IntoElement)]
pub struct Row {
    what: SharedString,
    value: Option<SharedString>,
    /// Длинное значение переносится, а не обрезается многоточием.
    wrap: bool,
    last: bool,
}

impl Row {
    pub fn new(what: impl Into<SharedString>) -> Self {
        Self {
            what: what.into(),
            value: None,
            wrap: false,
            last: false,
        }
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Значению разрешено перенестись: путь или список портов обрезать нельзя.
    pub fn wrap(mut self, wrap: bool) -> Self {
        self.wrap = wrap;
        self
    }

    fn last(mut self, last: bool) -> Self {
        self.last = last;
        self
    }
}

impl RenderOnce for Row {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        h_flex()
            .w_full()
            .gap(px(11.))
            .px(px(10.))
            .py(px(6.))
            .when(!self.last, |this| {
                this.border_b_1().border_color(t.border.opacity(0.6))
            })
            .when(self.wrap, |this| this.items_start())
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(crate::theme::size::KV)
                    .child(self.what),
            )
            .when_some(self.value, |this, value| {
                this.child(
                    div()
                        .when(!self.wrap, |this| this.flex_shrink_0())
                        .when(self.wrap, |this| this.max_w(gpui::relative(0.55)))
                        .font_family("JetBrains Mono")
                        .text_size(crate::theme::size::NOTE)
                        .text_color(t.muted_foreground)
                        .child(value),
                )
            })
    }
}

/// Плотный блок строк: линия сверху и разделители между.
#[derive(IntoElement)]
pub struct Rows {
    rows: Vec<Row>,
}

impl Rows {
    pub fn new() -> Self {
        Self { rows: Vec::new() }
    }

    pub fn row(mut self, row: Row) -> Self {
        self.rows.push(row);
        self
    }
}

impl Default for Rows {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Rows {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let line = cx.theme().border.opacity(0.6);
        let last = self.rows.len().saturating_sub(1);
        v_flex()
            .w_full()
            .border_t_1()
            .border_color(line)
            .children(
                self.rows
                    .into_iter()
                    .enumerate()
                    .map(|(i, row)| row.last(i == last)),
            )
    }
}

/// Ключ: подпись и значение в одну строку.
///
/// В чертеже (`mock-ui.css`, `.key`) это отпечаток, срок, номер — то, что
/// сверяют посимвольно и переписывают в другое место. Поэтому значение
/// моноширинное, насыщеннее подписи и с разрядкой: в столбце из шестнадцати
/// пар шестнадцатеричных цифр глаз иначе теряет место.
///
/// Отличается от [`Row`] тем, что не выравнивается по правому краю: это не
/// столбец значений, а одна подпись под заголовком.
#[derive(IntoElement)]
pub struct Key {
    what: SharedString,
    value: SharedString,
    /// Можно ли забрать значение себе.
    ///
    /// Адрес, по которому к службе ходят клиенты, и токен человек не
    /// перепечатывает глазами: он их переносит. Чертёж просит копирование у
    /// каждого такого значения, и действие стоит **у значения**, а не внизу
    /// панели — там его повторять незачем.
    copy: bool,
}

impl Key {
    pub fn new(what: impl Into<SharedString>, value: impl Into<SharedString>) -> Self {
        Self {
            what: what.into(),
            value: value.into(),
            copy: false,
        }
    }

    /// Значение, которое переносят к себе: рядом встаёт кнопка копирования.
    pub fn copyable(mut self) -> Self {
        self.copy = true;
        self
    }
}

impl RenderOnce for Key {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        h_flex()
            .gap(px(8.))
            .items_baseline()
            .text_size(crate::theme::size::KV)
            .text_color(cx.theme().muted_foreground)
            .child(self.what)
            .child(
                div()
                    .font_family(crate::theme::MONO)
                    .text_size(crate::theme::size::TITLE)
                    .font_weight(crate::theme::weight::NAME)
                    .text_color(cx.theme().foreground)
                    .child(self.value.clone()),
            )
            .when(self.copy, |this| {
                let value = self.value.clone();
                this.child(
                    crate::IconButton::bare("copy", "icons/copy.svg").on_click(
                        move |_, _, cx: &mut App| {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                value.to_string(),
                            ));
                        },
                    ),
                )
            })
    }
}

impl Rows {
    /// Строки из перечня. Самый частый случай: ряды рисуются по записям, а не
    /// перечисляются рукой.
    pub fn rows(mut self, rows: impl IntoIterator<Item = Row>) -> Self {
        self.rows.extend(rows);
        self
    }
}
