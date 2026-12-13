//! Строй окна: рейка слева, работа посередине, панель справа.
//!
//! Состояния не держит и в слоты не заглядывает — см. правила отрисовки в
//! `lib.rs`. Слот пустой — его места нет: журнал идёт во всю ширину, а экран
//! подключения обходится без рейки, и обоим хватает того же строя.

use gpui::{
    div, prelude::FluentBuilder, px, AnyView, App, IntoElement, ParentElement, RenderOnce,
    StyleRefinement, Styled, Window,
};
use gpui_component::{h_flex, v_flex, ActiveTheme};

/// Рейка: выверено по отрисовке, в спеке то же число.
const RAIL: f32 = 252.;

/// Панель просмотра: доля окна, а не постоянное число.
///
/// Правило взято у thunderbolt (`content-view/panel-width.ts`): ширина правой
/// панели считается долей окна и прижимается потолком в пикселях, иначе на
/// развёрнутом окне панель раздувается, а на узком душит содержимое.
/// Доля наша: 338 из 1440 по чертежу.
const PANEL_SHARE: f32 = 0.235;
/// Пол панели. Ниже нельзя: ширины строк в чертеже выверены на 338, и на
/// меньшем значения начинают обрезаться молча (`check-fit.py`).
const PANEL_MIN: f32 = 338.;
/// Потолок панели. У thunderbolt он 1080 px, но там в панели документ; у нас
/// пары «имя — значение», и дальше этого они просто растягиваются.
const PANEL_MAX: f32 = 520.;

/// Пол середины. Число их, из `main-layout.tsx`: `minSize: '360px'` — пол
/// содержимого, ниже которого колонку не сжимают.
pub const FLOOR: f32 = 360.;

/// Стиль кешированного столбца.
///
/// Кеш вида в GPUI не умолчание, а запрос: `Entity::cached` — единственная
/// ветка, где отрисовка переиспользуется (`view.rs`). Размер при этом обязан
/// быть определённым — кешированный вид раскладывается по этому стилю, а не по
/// содержимому. Рейка и панель его имеют, середина нет: она делит остаток.
fn column(width: f32) -> StyleRefinement {
    StyleRefinement::default().w(px(width)).h_full()
}

/// Ширина панели для окна такой ширины.
fn panel_width(viewport: f32) -> f32 {
    (viewport * PANEL_SHARE).clamp(PANEL_MIN, PANEL_MAX)
}

/// Свёрнутая рейка: уже неё не бывает, иначе остаётся рамка без содержимого.
pub const RAIL_MIN: f32 = 48.;

/// Наименьшее окно, в котором строй ещё имеет смысл: свёрнутая рейка и пол
/// середины. Приложение ставит это в `window_min_size` — иначе окно сжимают
/// так, что от работы остаётся полоса.
pub const MIN_WINDOW: f32 = RAIL_MIN + FLOOR;

/// Что получилось у раскладки при такой ширине окна.
#[derive(Debug, PartialEq)]
pub struct Layout {
    pub rail: f32,
    pub panel: f32,
    /// Панель легла поверх середины: ширины на колонку не хватило.
    pub floats: bool,
    /// Ширина, остающаяся середине. Ниже пола не опускается.
    pub work: f32,
}

/// Вся арифметика строя в одном месте и без отрисовки — чтобы её можно было
/// проверить, а не разглядывать на экране.
pub fn layout(viewport: f32, rail: Option<f32>, panel: Option<f32>) -> Layout {
    let rail = rail.map(|w| w.max(RAIL_MIN)).unwrap_or(0.);
    let panel = panel.unwrap_or_else(|| panel_width(viewport));
    let floats = !panel_fits(viewport, rail, panel);
    let work = if floats {
        (viewport - rail).max(FLOOR)
    } else {
        (viewport - rail - panel).max(FLOOR)
    };
    Layout { rail, panel, floats, work }
}

/// Хватает ли ширины, чтобы панель стояла колонкой рядом с серединой.
///
/// Правило обеих ссылок одно: уступает панель, а не содержимое. Не хватило —
/// панель ложится поверх середины, и раздел остаётся читаемым. У thunderbolt
/// на этом месте окно уже узкое, и панель открывается поверх модальным окном.
fn panel_fits(viewport: f32, rail: f32, panel: f32) -> bool {
    viewport - rail - panel >= FLOOR
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_width_follows_window() {
        // Окно из чертежа даёт ровно чертёжные 338.
        assert_eq!(panel_width(1440.), 338.4);
        // Узкое окно не делает панель уже пола.
        assert_eq!(panel_width(1000.), PANEL_MIN);
        // Развёрнутое на большом экране упирается в потолок.
        assert_eq!(panel_width(3840.), PANEL_MAX);
    }

    #[test]
    fn layout_keeps_work_floor() {
        // Окно из чертежа: все трое на местах.
        let r = layout(1440., Some(RAIL), Some(338.));
        assert!(!r.floats);
        assert_eq!(r.work, 1440. - RAIL - 338.);

        // Узкое окно: панель легла поверх, середина не ушла ниже пола.
        let r = layout(900., Some(RAIL), Some(338.));
        assert!(r.floats);
        assert_eq!(r.work, 900. - RAIL);
        assert!(r.work >= FLOOR);

        // Рейки нет вовсе - её ширина не отнимается.
        let r = layout(900., None, Some(338.));
        assert_eq!(r.rail, 0.);
        assert!(!r.floats, "без рейки панель снова помещается колонкой");

        // Рейку просят уже свёрнутой - ниже RAIL_MIN не опускается.
        assert_eq!(layout(1440., Some(0.), None).rail, RAIL_MIN);

        // Окно в наименьший размер: середина ровно на полу.
        assert_eq!(layout(MIN_WINDOW, Some(RAIL_MIN), None).work, FLOOR);
    }

    #[test]
    fn panel_yields_before_content() {
        let p = panel_width(1440.);
        assert!(panel_fits(1440., RAIL, p));
        // Ровно на полу — ещё колонка.
        assert!(panel_fits(RAIL + p + FLOOR, RAIL, p));
        // На пиксель уже — панель ложится поверх.
        assert!(!panel_fits(RAIL + p + FLOOR - 1., RAIL, p));
        // Рейка свёрнута — середине снова хватает, и панель возвращается.
        assert!(panel_fits(RAIL + p + FLOOR - 1., 48., p));
    }
}

#[derive(IntoElement)]
pub struct Shell {
    rail: Option<AnyView>,
    chrome: Option<AnyView>,
    work: AnyView,
    panel: Option<AnyView>,
    menu: Option<AnyView>,
    rail_width: f32,
    /// Задана вызывающим — иначе считается от ширины окна.
    panel_width: Option<f32>,
}

impl Shell {
    /// Середина обязательна: окна без работы не бывает.
    pub fn new(work: impl Into<AnyView>) -> Self {
        Self {
            rail: None,
            chrome: None,
            work: work.into(),
            panel: None,
            menu: None,
            rail_width: RAIL,
            panel_width: None,
        }
    }

    pub fn rail(mut self, rail: impl Into<AnyView>) -> Self {
        self.rail = Some(rail.into());
        self
    }

    /// Кнопки окна. Стоят над работой, а не над рейкой.
    pub fn chrome(mut self, chrome: impl Into<AnyView>) -> Self {
        self.chrome = Some(chrome.into());
        self
    }

    pub fn panel(mut self, panel: impl Into<AnyView>) -> Self {
        self.panel = Some(panel.into());
        self
    }

    /// Меню троеточия. Всплывает над работой и высоты не занимает.
    pub fn menu(mut self, menu: impl Into<AnyView>) -> Self {
        self.menu = Some(menu.into());
        self
    }

    /// Свёрнутая рейка — та же рейка другой ширины: вид в слоте остаётся тот
    /// же, и сворачивание не стоит перерисовки разделов.
    pub fn rail_width(mut self, width: f32) -> Self {
        self.rail_width = width;
        self
    }

    /// Переопределить ширину панели. Без этого она считается долей окна,
    /// и так и надо: правило живёт в одном месте.
    pub fn panel_width(mut self, width: f32) -> Self {
        self.panel_width = Some(width);
        self
    }
}

impl RenderOnce for Shell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let line = cx.theme().border;
        let viewport: f32 = window.viewport_size().width.into();
        let r = layout(
            viewport,
            self.rail.is_some().then_some(self.rail_width),
            self.panel
                .is_some()
                .then(|| self.panel_width.unwrap_or_else(|| panel_width(viewport))),
        );
        let (rail_w, panel_w) = (r.rail, r.panel);
        let floats = self.panel.is_some() && r.floats;

        h_flex()
            .size_full()
            .bg(cx.theme().background)
            .when_some(self.rail, |this, rail| {
                this.child(
                    div()
                        .flex_shrink_0()
                        .w(px(rail_w))
                        .h_full()
                        .border_r_1()
                        .border_color(line)
                        .child(rail.cached(column(rail_w))),
                )
            })
            .child(
                // Работа и панель делят остаток. `min_w_0` обязателен: без него
                // длинная строка внутри распирает колонку, и панель уезжает.
                h_flex()
                    .relative()
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(
                        v_flex()
                            .relative()
                            .flex_1()
                            .min_w(px(FLOOR))
                            .h_full()
                            .when_some(self.chrome, |this, chrome| this.child(chrome))
                            .child(div().flex_1().min_h_0().child(self.work))
                            .when_some(self.menu, |this, menu| {
                                this.child(div().absolute().top_0().right_0().child(menu))
                            }),
                    )
                    .when_some(self.panel, |this, panel| {
                        let column_div = div()
                            .w(px(panel_w))
                            .h_full()
                            .border_l_1()
                            .border_color(line)
                            .bg(cx.theme().popover)
                            .child(panel.cached(column(panel_w)));
                        if floats {
                            // Места нет: панель ложится поверх середины, прижатая
                            // вправо. Середина сохраняет ширину и остаётся читаемой.
                            this.child(
                                div()
                                    .absolute()
                                    .top_0()
                                    .right_0()
                                    .bottom_0()
                                    .child(column_div),
                            )
                        } else {
                            this.child(column_div.flex_shrink_0())
                        }
                    }),
            )
    }
}
