//! Полоса доли: сколько из сколького сделано.
//!
//! **Зачем орган.** Долго идущее дело обязано показывать, сколько прошло, —
//! иначе человек не отличит работу от зависания. Витрина рисовала полосу
//! своим замыканием, окно 1c-connect — своим.
//!
//! **Число рядом с полосой обязательно.** Без него видно долю, но не видно,
//! доля ЧЕГО: «половина» это два из четырёх или сорок из восьмидесяти —
//! решения человека это меняет.
//!
//! **Толщина четыре, а не чертёжные шесть:** сплошная заливка в шесть точек
//! читается грубо и перебивает собой строки вокруг.
//!
//! **Подложка линией, а не приглушённым:** `muted` на светлой половине даёт
//! 1,19:1 к бумаге, и несделанной доли попросту не видно.

use gpui::{div, px, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window};
use gpui_component::{h_flex, ActiveTheme};

#[derive(IntoElement)]
pub struct Share {
    done: f32,
    count: SharedString,
}

impl Share {
    /// `done` — доля сделанного, от 0 до 1. `count` — то же числом: «3 из 5».
    pub fn new(done: f32, count: impl Into<SharedString>) -> Self {
        debug_assert!(
            (0. ..=1.).contains(&done),
            "доля полосы вне 0..1 ({done}) — полоса нарисуется пустой или вылезет за край; считайте долю у себя, а не отдавайте сырое число"
        );
        Self {
            done,
            count: count.into(),
        }
    }
}

impl RenderOnce for Share {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        h_flex()
            .w_full()
            .gap_3()
            .items_center()
            .child(
                div()
                    .flex_1()
                    .h(px(4.))
                    .rounded(px(2.))
                    .bg(t.border)
                    .overflow_hidden()
                    .child(
                        div()
                            .h_full()
                            .w(gpui::relative(self.done))
                            .rounded(px(2.))
                            .bg(t.foreground.opacity(0.7)),
                    ),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .font_family(crate::theme::MONO)
                    .text_size(crate::theme::size::NOTE)
                    .text_color(crate::theme::caption(cx))
                    .child(self.count),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Паника взята средством языка, как у `Dialog`: она срабатывает при
    /// СБОРКЕ органа, до отрисовки, и потому контекста окна не требует.
    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "доля полосы вне 0..1")]
    fn a_share_above_one_is_a_caller_mistake() {
        let _ = Share::new(1.4, "7 из 5");
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "доля полосы вне 0..1")]
    fn a_negative_share_is_a_caller_mistake() {
        let _ = Share::new(-0.2, "нет");
    }

    /// Края входят: пустое дело и законченное — обычные доли, а не ошибка.
    #[test]
    fn both_ends_are_allowed() {
        let _ = Share::new(0., "0 из 5");
        let _ = Share::new(1., "5 из 5");
    }
}
