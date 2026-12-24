//! Поиск по перечню: строка со значком.
//!
//! В чертеже (`mock-ui.css`, `.find`) это не поле формы, а отдельный род:
//! подложка карточки, рост 33, значок лупы слева приглушённым, отбивка снизу
//! 14. Разница с полем формы в том, что поиск ничего не вводит в машину — он
//! сужает то, что уже на экране.
//!
//! Внутри настоящий `Input` набора: каретка, выделение, правка клавиатурой.
//! Рамку он не рисует — её рисует сам орган, иначе рамок было бы две.
//!
//! Подсказку в пустой строке ставят на состоянии (`InputState::placeholder`),
//! а не здесь: она часть самого поля, а не его оправы.
//!
//! **Свёрнутый поиск** ([`Find::tucked`]) — тот же орган в полосе заголовка,
//! где строке всё время не место: до нажатия он один значок, по нажатию
//! раскрывается вправо. Значок при этом НЕ МЕНЯЕТСЯ и НЕ ДВОИТСЯ — та самая
//! лупа, по которой нажали, и становится лупой раскрытой строки. Рисовать
//! рядом вторую значило бы спрашивать человека, которая из них его.

use gpui::{
    div, ease_out_quint, prelude::FluentBuilder, px, Animation, AnimationExt, App, Entity,
    IntoElement, ParentElement, RenderOnce, Styled, Window,
};
use gpui_component::{
    h_flex,
    input::{Input, InputState},
    ActiveTheme, Icon,
};
use std::{rc::Rc, time::Duration};

/// Ширина раскрытого свёрнутого поиска.
///
/// Число, а не доля полосы: запрос тут короткий — имя или путь, — а
/// растянутая через пол-заголовка строка обещала бы длинный ввод и отнимала
/// бы место у вкладок.
const TUCKED_WIDTH: f32 = 280.;

/// `crate::Handler` сюда не годится — он под `&ClickEvent`, а свёртке событие
/// не нужно: она знает только «нажали». Свой алиас, как у свича в `chip.rs`.
type ToggleHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Свёрнутое состояние: раскрыт ли поиск и что делать по лупе.
struct Tuck {
    open: bool,
    on_toggle: ToggleHandler,
}

#[derive(IntoElement)]
pub struct Find {
    state: Entity<InputState>,
    tuck: Option<Tuck>,
}

impl Find {
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            tuck: None,
        }
    }

    /// Свернуть поиск в значок: до нажатия видна одна лупа, по нажатию строка
    /// раскрывается вправо от неё.
    ///
    /// Раскрыт он или нет, помнит ЗОВУЩИЙ: орган отрисовывается заново на
    /// каждый кадр и своего прошлого не знает. Ему же решать, куда вести
    /// каретку после раскрытия, — поле чужое.
    pub fn tucked(mut self, open: bool, on_toggle: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.tuck = Some(Tuck {
            open,
            on_toggle: Rc::new(on_toggle),
        });
        self
    }
}

impl RenderOnce for Find {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let tuck = self.tuck;
        // Без свёртки поиск раскрыт всегда: это обычная строка в разделе.
        let open = tuck.as_ref().is_none_or(|tuck| tuck.open);
        let collapsed = f32::from(crate::theme::height::GLYPH_BOX);

        h_flex()
            .h(crate::theme::height::CONTROL)
            .gap(px(8.))
            .items_center()
            // Рамка с подложкой — только у раскрытого. Свёрнутый стоит в
            // полосе заголовка рядом с прочими значками и обязан быть одним
            // из них, а не полем шириной в кнопку.
            .when(open, |this| {
                this.rounded(t.radius)
                    .border_1()
                    .border_color(t.border)
                    .bg(t.group_box)
            })
            .map(|this| match &tuck {
                // Поле в разделе: во всю ширину, поля по чертежу.
                None => this.w_full().px(px(10.)),
                // Свёрнутый: слева поля нет вовсе — его даёт сама кнопка
                // (`GLYPH_BOX` вокруг знака). Так лупа стоит там же и до
                // нажатия, и после: строка раскрывается ВОКРУГ неё, а не
                // отодвигает её вбок.
                Some(_) => this.pr(px(10.)).overflow_hidden(),
            })
            .child(match &tuck {
                None => Icon::empty()
                    .path("icons/search.svg")
                    .size(px(14.))
                    .text_color(t.muted_foreground)
                    .into_any_element(),
                Some(tuck) => {
                    let on_toggle = tuck.on_toggle.clone();
                    crate::IconButton::bare("find-toggle", "icons/search.svg")
                        .tooltip(if tuck.open { "Закрыть поиск" } else { "Поиск" })
                        .on_click(move |_, window, cx| on_toggle(window, cx))
                        .into_any_element()
                }
            })
            .when(open, |this| {
                this.child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            Input::new(&self.state)
                                .appearance(false)
                                .context_menu(|menu, _, _| crate::field::russian_menu(menu)),
                        ),
                )
            })
            .map(|this| match &tuck {
                None => this.into_any_element(),
                // Раскрытие то же, что у висячей панели: 180 мс с замедлением
                // к концу. Появись строка разом — она читалась бы чужой,
                // прилетевшей в заголовок, а не раскрытой из лупы.
                //
                // `with_animation` сам уважает `reduce_motion`.
                Some(tuck) if tuck.open => this
                    .with_animation(
                        "find-open",
                        Animation::new(Duration::from_millis(180))
                            .with_easing(ease_out_quint()),
                        move |this, delta| {
                            this.w(px(collapsed + (TUCKED_WIDTH - collapsed) * delta))
                        },
                    )
                    .into_any_element(),
                Some(_) => this.w(px(collapsed)).into_any_element(),
            })
    }
}
