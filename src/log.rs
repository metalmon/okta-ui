//! Журнал: подпись дня, заголовок дела, строка о том, что случилось.
//!
//! **Зачем орган.** Журнал — это то, куда смотрят, когда что-то пошло не так,
//! и строки в нём обязаны быть одинаковыми: глаз ищет по столбцу времени и по
//! столбцу отметок, а не читает каждую строку целиком. Витрина рисовала
//! строку своим замыканием, окно 1c-connect — своим.
//!
//! **Форм три, а орган один.** Кроме записи журнал держит две подписи:
//! заголовок дела («Выгрузка · 16:51») и подпись дня («Сегодня»). Они не
//! украшение, а то, чем сплошной лист делится на читаемые куски, — и пока их
//! здесь не было, окно рисовало их само, рядом с нашей строкой. Один орган на
//! три формы ([`LogLine::new`], [`LogLine::head`], [`LogLine::day`]) не даёт
//! им разойтись в кегле, цвете и отбивке.
//!
//! **Отметка — ОДНА мера.** Витрина передавала знак и его цвет двумя
//! доводами, и ничто не мешало поставить зелёный восклицательный знак. Здесь
//! мера одна — [`crate::Mark`], — а знак и цвет выводятся из неё.
//!
//! **Знак здесь свой, не чиповый.** У чипа «сделано» рисуется значком
//! (`check.svg`), а журнал весь набран моноширинным и стоит столбцами:
//! значок в столбце шириной в знак сидит криво и сбивает ряд. Поэтому здесь
//! один знак из шрифта.
//!
//! **Час у заголовка дела — справа, у записи — слева.** Это не разнобой:
//! заголовок читают строкой «что и когда», а записи под ним — столбцом, и
//! столбец начинается временем. Второго начертания часа при этом нет: оба
//! набраны `NOTE` приглушённым и моноширинным.

use gpui::{
    div, px, App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
};
use gpui_component::{h_flex, ActiveTheme};

use crate::Mark;

/// Какой из трёх форм стоит строка. Мера одна: вид выводится отсюда, а не
/// приходит рядом вторым признаком.
enum Form {
    /// Запись: время, отметка, что случилось.
    Entry {
        time: SharedString,
        mark: Mark,
        text: SharedString,
    },
    /// Заголовок дела: что делали и когда начали.
    Head {
        title: SharedString,
        time: SharedString,
    },
    /// Подпись дня: «Сегодня», «25 декабря».
    Day { label: SharedString },
}

#[derive(IntoElement)]
pub struct LogLine {
    form: Form,
}

impl LogLine {
    /// Запись журнала.
    pub fn new(time: impl Into<SharedString>, mark: Mark, text: impl Into<SharedString>) -> Self {
        Self {
            form: Form::Entry {
                time: time.into(),
                mark,
                text: text.into(),
            },
        }
    }

    /// Заголовок дела: слева что делали, справа когда начали. Отметки у него
    /// нет — приговор выносят записи под ним, а не само дело.
    pub fn head(title: impl Into<SharedString>, time: impl Into<SharedString>) -> Self {
        Self {
            form: Form::Head {
                title: title.into(),
                time: time.into(),
            },
        }
    }

    /// Подпись дня — посередине, приглушённой, между теми же волосяными
    /// линиями, которыми разделены записи. Не слева полужирным: иначе она
    /// читается заголовком дела, а день — это не дело.
    pub fn day(label: impl Into<SharedString>) -> Self {
        Self {
            form: Form::Day {
                label: label.into(),
            },
        }
    }
}

impl RenderOnce for LogLine {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let line = t.border.opacity(0.4);
        let dim = crate::theme::caption(cx);

        match self.form {
            Form::Entry { time, mark, text } => {
                let (glyph, color) = match mark {
                    Mark::Ok => ("+", t.success),
                    Mark::Warn => ("!", t.warning),
                    Mark::Bad => ("!", t.danger),
                    Mark::Busy => ("…", t.info),
                    Mark::Off => ("–", dim),
                    Mark::None => ("·", dim),
                };

                h_flex()
                    .w_full()
                    .gap_3()
                    .py(px(2.))
                    .border_b_1()
                    .border_color(line)
                    .font_family(crate::theme::MONO)
                    .text_size(crate::theme::size::NOTE)
                    .child(div().w(px(62.)).flex_shrink_0().text_color(dim).child(time))
                    .child(
                        div()
                            .w(px(14.))
                            .flex_shrink_0()
                            .text_color(color)
                            .child(glyph),
                    )
                    // `min_w_0` обязателен: без него строка не переносится, а
                    // уезжает под край колонки и молча обрезается.
                    .child(div().flex_1().min_w_0().child(text))
            }
            Form::Head { title, time } => h_flex()
                .w_full()
                .mt_2()
                .pb_1()
                .gap_2()
                .items_baseline()
                .justify_between()
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_size(crate::theme::size::KV)
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title),
                )
                // `flex_shrink_0` — чтобы длинное имя дела слева не съедало
                // пять знаков часа.
                .child(
                    div()
                        .flex_shrink_0()
                        .font_family(crate::theme::MONO)
                        .text_size(crate::theme::size::NOTE)
                        .text_color(dim)
                        .child(time),
                ),
            Form::Day { label } => h_flex()
                .w_full()
                .mt_2()
                .pb_1()
                .border_b_1()
                .border_color(line)
                .justify_center()
                .child(
                    div()
                        .text_size(crate::theme::size::NOTE)
                        .text_color(dim)
                        .child(label),
                ),
        }
    }
}
