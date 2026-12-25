//! Полоса хода: дело идёт, а сколько осталось — неизвестно.
//!
//! **Зачем орган, когда есть [`crate::Share`].** Доля отвечает на вопрос
//! «сколько из сколького» и требует числа. Но половина долгих дел числа не
//! знает вовсе: git-обмен, подъём туннеля, опрос состояния. Сказать про них
//! долю нечем, а молчать нельзя — иначе человек не отличит работу от
//! зависания. Это и есть второй орган, а не второй вид первого: у доли
//! обязательное число, у хода его нет и быть не может.
//!
//! **Полоса стоит всегда, меняется только то, что по ней едет.** В покое —
//! та же линия, прижатая к низу: высота разделителя между состояниями не
//! меняется, и содержимое над ней не прыгает на две точки туда-сюда.
//!
//! **Бегунок, а не пульс:** 40 % ширины, полтора круга в секунду, плавный
//! разгон и торможение. Возврат в начало мгновенный — затухания нет
//! (решение контролёра 18.10.2026): затухающий бегунок читается концом
//! дела, которое на самом деле продолжается.
//!
//! Заливка та же, что у сделанной доли ([`crate::Share`]): `foreground`
//! в семь десятых. Одно дело — один цвет, на каком бы из двух органов оно
//! ни показывалось.

use std::time::Duration;

use gpui::{
    div, ease_in_out, prelude::FluentBuilder, px, relative, Animation, AnimationExt, App,
    IntoElement, ParentElement, RenderOnce, Styled, Window,
};
use gpui_component::ActiveTheme;

/// Высота полосы. Из чертежа установщика (`app.css`, `.progress`) — обе
/// программы дышат одинаково (заказчик 19.10.2026).
const TRACK: f32 = 2.;

/// Доля ширины, которую занимает бегунок, и время круга.
const THUMB: f32 = 0.4;
const LAP: u64 = 1400;

#[derive(IntoElement)]
pub struct Pace {
    going: bool,
}

impl Pace {
    /// `going` — идёт ли дело. Своего состояния орган не держит: что идёт, а
    /// что кончилось, знает приложение.
    pub fn new(going: bool) -> Self {
        Self { going }
    }
}

impl RenderOnce for Pace {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let line = t.border.opacity(0.6);

        div()
            .w_full()
            .h(px(TRACK))
            .when(self.going, |this| {
                // `overflow_hidden`: бегунок едет от −40 % до 100 % ширины и
                // без обрезки высовывался бы за концы линии в поля окна.
                this.relative().overflow_hidden().bg(line).child(
                    div()
                        .absolute()
                        .top_0()
                        .h(px(TRACK))
                        .w(relative(THUMB))
                        .rounded_full()
                        .bg(t.foreground.opacity(0.7))
                        .with_animation(
                            "pace-thumb",
                            Animation::new(Duration::from_millis(LAP))
                                .repeat()
                                .with_easing(ease_in_out),
                            |d, at| d.left(relative(-THUMB + (1. + THUMB) * at)),
                        ),
                )
            })
            .when(!self.going, |this| {
                // Покой: волосяная линия, прижатая к низу полосы.
                this.child(div().w_full().h(px(1.)).mt(px(1.)).bg(line))
            })
    }
}
