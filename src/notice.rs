//! Замечание и тревога: что человеку надо знать прямо сейчас.
//!
//! **Зачем орган.** Про беду окно говорит либо строкой журнала (туда смотрят,
//! когда ищут), либо замечанием (его видят, не ища). Витрина рисовала его
//! своим замыканием, окно 1c-connect — своим.
//!
//! **Громкость выводится из меры, а не задаётся отдельно.** Витрина
//! передавала цвет и признак `loud` двумя доводами, и они могли разойтись:
//! жёлтый знак на красной подложке. Мера одна — [`crate::Mark`]: тревога
//! ([`Mark::Bad`]) берёт подложку и полный тон текста, замечание
//! ([`Mark::Warn`]) обходится знаком.
//!
//! **Поля у обоих одни.** Разница только в подложке: разъехавшись по
//! вертикали, два «!» читались как разные знаки, а не как одно и то же разной
//! силы.

use gpui::{div, prelude::FluentBuilder, px, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window};
use gpui_component::{h_flex, ActiveTheme};

use crate::Mark;

#[derive(IntoElement)]
pub struct Notice {
    mark: Mark,
    text: SharedString,
}

impl Notice {
    /// Тревога — [`Mark::Bad`], замечание — [`Mark::Warn`].
    pub fn new(mark: Mark, text: impl Into<SharedString>) -> Self {
        debug_assert!(
            matches!(mark, Mark::Warn | Mark::Bad),
            "замечание говорит только о беде: `Warn` — замечание, `Bad` — тревога. Про хорошее и про ход дела говорят строка журнала и полоса доли, а не замечание"
        );
        Self {
            mark,
            text: text.into(),
        }
    }
}

impl RenderOnce for Notice {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let loud = self.mark == Mark::Bad;
        let color = if loud { t.danger } else { t.warning };

        h_flex()
            .w_full()
            .gap_2()
            .items_start()
            .p_3()
            .rounded(t.radius)
            .when(loud, |this| this.bg(t.danger.opacity(0.07)))
            .child(
                div()
                    .w(px(10.))
                    .flex_shrink_0()
                    .text_color(color)
                    .font_family(crate::theme::MONO)
                    .child("!"),
            )
            .child(
                // `min_w_0` обязателен: без него строка не переносится, а
                // уезжает под край колонки и молча обрезается.
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(crate::theme::size::NOTE)
                    .when(!loud, |this| this.text_color(crate::theme::caption(cx)))
                    .child(self.text),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "замечание говорит только о беде")]
    fn a_notice_about_something_good_is_a_caller_mistake() {
        let _ = Notice::new(Mark::Ok, "всё хорошо");
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "замечание говорит только о беде")]
    fn a_notice_about_work_in_progress_is_a_caller_mistake() {
        let _ = Notice::new(Mark::Busy, "идёт");
    }

    #[test]
    fn both_degrees_of_trouble_are_allowed() {
        let _ = Notice::new(Mark::Warn, "замечание");
        let _ = Notice::new(Mark::Bad, "тревога");
    }
}
