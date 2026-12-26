//! Плотная строка: имя слева, значение справа.
//!
//! Самый частый орган чертежа — 289 применений. Отличается от чипа назначением,
//! и разница эта не украшательство: **чип нажимают, строку читают**
//! (`spec-gpui-screens.md`: «строки-чипы там, где в них тыкают; плотный блок с
//! разделителями там, где их читают. Разница между чипом и строкой кодирует,
//! кликабельно ли»).
//!
//! Значение — моноширинным с табличными цифрами: столбец чисел должен
//! читаться столбцом, а не рябить. Моноширинный остаётся путям, ключам и
//! числам — ради чего он и заведён; прозаическому значению (`prose`)
//! положено обычное начертание с переносом по словам.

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
    /// Длинное значение переносится, а не обрезается многоточием: явная доля
    /// 55% ширины вместо расчёта по месту, что останется после имени.
    wrap: bool,
    /// Значение — проза, а не код: обычное начертание, перенос по словам.
    /// Моноширинный остаётся путям, ключам и числам — ради чего он и заведён.
    prose: bool,
    last: bool,
}

impl Row {
    pub fn new(what: impl Into<SharedString>) -> Self {
        Self {
            what: what.into(),
            value: None,
            wrap: false,
            prose: false,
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

    /// Значение читается прозой: обычное начертание с переносом по словам
    /// вместо моноширинного. Моноширинный остаётся путям, ключам и числам —
    /// ради чего он и заведён.
    ///
    /// Кегль не меняет: `size::NOTE` у значения держится на той же роли, что
    /// и его цвет (`muted_foreground`) — вторая, подчинённая половина пары
    /// «имя — значение» (так же у подзаголовка `Panel` и подписи `Card`,
    /// обоих обычным начертанием и тем же `NOTE`). Прозаическое значение
    /// этой роли не меняет, поэтому кегль остаётся прежним — меняются только
    /// начертание и перенос.
    ///
    /// Независим от [`wrap`](Self::wrap) — у них разный предмет: `wrap`
    /// задаёт явную долю ширины (55%), `prose` — начертание и перенос.
    /// Все четыре сочетания осмысленны:
    /// - ни то ни другое (умолчание) — как сейчас: моноширинный остаётся на
    ///   своей полной ширине, не сжимается;
    /// - только `wrap` — как сейчас: моноширинный, но прижат к 55% и
    ///   переносится — путь, список портов;
    /// - только `prose` — обычное начертание, сжимается и переносится тем,
    ///   что останется после имени в строке; доли не называет никто;
    /// - оба разом — обычное начертание, явно прижатое к 55%: длинная проза,
    ///   которой нужна гарантия места под имя, а не расчёт по остатку.
    pub fn prose(mut self, prose: bool) -> Self {
        self.prose = prose;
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
            .when(self.wrap || self.prose, |this| this.items_start())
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
                        .when(!self.wrap && !self.prose, |this| this.flex_shrink_0())
                        .when(self.wrap, |this| this.max_w(gpui::relative(0.55)))
                        .when(!self.prose, |this| this.font_family("JetBrains Mono"))
                        .text_size(crate::theme::size::NOTE)
                        .text_color(crate::theme::caption(cx))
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
            .text_color(crate::theme::caption(cx))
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
                    // По базовой линии кнопка не выравнивается: у подписи и
                    // значения она есть, у коробки 30×30 — нет, и по чужой
                    // базовой линии значок проваливается ниже строки.
                    // `self_center` ставит его по середине строки, как у всех
                    // прочих органов со значком.
                    div().self_center().child(
                        crate::IconButton::bare("copy", "icons/copy.svg").on_click(
                            move |_, _, cx: &mut App| {
                                cx.write_to_clipboard(gpui::ClipboardItem::new_string(
                                    value.to_string(),
                                ));
                            },
                        ),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_value_is_monospaced_unless_told_otherwise() {
        assert!(!Row::new("Порт").value("8081").prose);
    }

    #[test]
    fn prose_turns_the_mono_off() {
        assert!(Row::new("Это соединение").value("принимаю подключения").prose(true).prose);
    }
}
