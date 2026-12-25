//! Строй окна: рейка слева, работа посередине, панель справа.
//!
//! Состояния не держит и в слоты не заглядывает — см. правила отрисовки в
//! `lib.rs`. Слот пустой — его места нет: журнал идёт во всю ширину, а экран
//! подключения обходится без рейки, и обоим хватает того же строя.

use gpui::{
    div, ease_out_quint, prelude::FluentBuilder, px, Animation, AnimationExt, AnyView, App,
    InteractiveElement, IntoElement, ParentElement, RenderOnce, StyleRefinement, Styled, Window,
};
use std::time::Duration;
use gpui_component::{h_flex, v_flex, ActiveTheme};

use crate::theme::height::TITLE_BAR;

/// Рейка: выверено по отрисовке, в спеке то же число.
pub const RAIL: f32 = 252.;

/// Панель просмотра: доля окна, а не постоянное число.
///
/// Правило взято у thunderbolt (`content-view/panel-width.ts`): ширина правой
/// панели считается долей окна и прижимается потолком в пикселях, иначе на
/// развёрнутом окне панель раздувается, а на узком душит содержимое.
/// Доля взята с чертежа: панель там примерно треть окна.
const PANEL_SHARE: f32 = 0.3;
/// Пол панели. Ниже нельзя: ширины строк в чертеже выверены на 338, и на
/// меньшем значения начинают обрезаться молча (`check-fit.py`).
const PANEL_MIN: f32 = 400.;
/// Потолок панели. У thunderbolt он 1080 px, но там в панели документ; у нас
/// пары «имя — значение», и дальше этого они просто растягиваются.
const PANEL_MAX: f32 = 600.;

/// Мера колонки раздела: ширина, на которой строку ещё читают глазами, а не
/// водят головой. Пол — из чертежа (`mock-ui.css`, `.col`), потолок — чтобы
/// на развёрнутом окне строка не растягивалась через весь экран.
const MEASURE: f32 = 620.;
const MEASURE_MAX: f32 = 900.;
/// Та же колонка при открытой панели — уже (`.work.detail .col`): место ушло
/// под панель. Прижимать её влево, как в чертеже, не стали: середина центрует
/// содержимое, и на широком окне так ровнее.
const MEASURE_WITH_PANEL: f32 = 450.;
const MEASURE_WITH_PANEL_MAX: f32 = 760.;
/// Какую долю свободного места занимает колонка, пока не упрётся в потолок.
const MEASURE_SHARE: f32 = 0.82;
/// Поля середины по бокам (`.body`).
///
/// Носитель один на весь ящик и лежит у прокрутки: полоса прокрутки уходит
/// ровно в это поле, и два числа тут разошлись бы молча — полоса встала бы
/// не у края значений.
use crate::scroll::GUTTER;
/// Отбивка висячей панели от краёв окна (`.float`: top 46, bottom 14). Та же
/// отбивка, что и у заголовка середины (`work_head`, см. `render`) — закон
/// один: заголовок раздела и верх панели стоят на одной высоте. Второго числа
/// тому же факту не заводим.
const PANEL_INSET: f32 = 14.;
/// Место, которое середина держит под панель (`.work.detail .body`:
/// `padding-right:362px` — панель плюс зазор).
const PANEL_RESERVE: f32 = 24.;
/// Поля чипа по бокам (`.chip`: `padding:7px 10px`). Шапка и подпись раздела
/// получают их же: иначе кнопка в шапке стоит по краю колонки, а стрелки
/// чипов утоплены, и правый край разъезжается.
const ROW_PAD: f32 = 10.;
/// Общий горизонт низа: подвал рейки и подпись раздела стоят на одной высоте.
/// Разъехавшись, они читаются как два разных низа у одного окна.
pub const FOOT_HEIGHT: f32 = 52.;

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

/// Мера колонки для такого окна.
///
/// Жёсткое число оставляет на широком экране провал между колонкой и панелью,
/// а без потолка строка растягивается через весь экран и её перестают читать.
/// Поэтому доля свободного места, прижатая полом и потолком.
pub fn measure(free: f32, has_panel: bool) -> f32 {
    let (floor, ceil) = if has_panel {
        (MEASURE_WITH_PANEL, MEASURE_WITH_PANEL_MAX)
    } else {
        (MEASURE, MEASURE_MAX)
    };
    (free * MEASURE_SHARE).clamp(floor, ceil)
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
///
/// Считается от свёрнутой рейки, и это честно только потому, что узкому окну
/// рейка сворачивается сама — см. [`rail_fits`]. Пока она не сворачивалась,
/// на 460 px содержимое обрезалось по правому краю без всякой прокрутки.
pub const MIN_WINDOW: f32 = RAIL_MIN + FLOOR;

/// Наименьшее окно для рейки такой ширины.
pub fn min_window(rail: f32) -> f32 {
    rail.max(RAIL_MIN) + FLOOR
}

/// Помещается ли развёрнутая рейка, не съедая пол середины.
///
/// Правило одно на двоих: по нему [`Shell`] отводит ширину столбца, а сама
/// рейка решает, рисовать ли подписи. Два места — один ответ, иначе рейка
/// нарисует слова в колонке на 48 px.
pub fn rail_fits(viewport: f32, rail: f32) -> bool {
    viewport - rail >= FLOOR
}

/// Что получилось у раскладки при такой ширине окна.
#[derive(Debug, PartialEq)]
pub struct Layout {
    pub rail: f32,
    pub panel: f32,
    /// Панель легла поверх середины: ширины на колонку не хватило.
    pub floats: bool,
    /// Ширина, остающаяся середине. Ниже пола не опускается.
    pub work: f32,
    /// Сколько места середина отводит под панель. У висячей — ноль: она лежит
    /// поверх, и держать под неё колонку значит душить раздел дважды.
    ///
    /// Это поле и есть ответ на вопрос «уступает панель или содержимое»:
    /// отрисовка спрашивает его, а не считает заново.
    pub reserve: f32,
    /// Высота полосы заголовка. Во второй компоновке вкладки живут в ней, и
    /// рейки нет вовсе.
    pub head: f32,
    /// Верх панели, отсчитанный от верха окна: `head + PANEL_INSET`.
    ///
    /// Для того, кто строит свою оболочку сам и кладёт панель по месту —
    /// как окно 1c-connect. `Shell` это поле нарочно не читает: у него
    /// панель уже сидит в потоке, сдвинутом высотой `chrome`, и подстановка
    /// готового верха сложила бы `head` дважды.
    pub panel_top: f32,
}

/// Висячая панель: вынужденная (`Fitted` — не хватило ширины на колонку) или
/// выбранная (`Over` — поверх даже там, где колонка бы поместилась).
#[derive(Debug, PartialEq)]
pub enum PanelMode {
    Fitted,
    Over,
}

/// Вся арифметика строя в одном месте и без отрисовки — чтобы её можно было
/// проверить, а не разглядывать на экране.
pub fn layout(viewport: f32, rail: Option<f32>, panel: Option<f32>) -> Layout {
    layout_with(viewport, rail, panel, PanelMode::Fitted)
}

/// Та же арифметика, но режим панели не вычисляется, а задаётся.
pub fn layout_with(
    viewport: f32,
    rail: Option<f32>,
    panel: Option<f32>,
    mode: PanelMode,
) -> Layout {
    let rail = rail.map(|w| w.max(RAIL_MIN)).unwrap_or(0.);
    let has_panel = panel.is_some();
    let panel = panel.unwrap_or(0.);
    let floats = match mode {
        PanelMode::Over => has_panel,
        PanelMode::Fitted => has_panel && !panel_fits(viewport, rail, panel),
    };
    // Висячая панель не шире места, над которым висит: на наименьшем окне
    // её пол (400) больше середины (360), и она наезжала на рейку. Полоска
    // раздела слева остаётся видной - по ней и понятно, что панель поверх.
    let panel = if floats {
        panel.min(viewport - rail - PANEL_INSET)
    } else {
        panel
    };
    let reserve = if has_panel && !floats {
        panel + PANEL_RESERVE
    } else {
        0.
    };
    let work = (viewport - rail - reserve).max(FLOOR);
    let head: f32 = TITLE_BAR.into();
    let panel_top = head + PANEL_INSET;
    Layout {
        rail,
        panel,
        floats,
        work,
        reserve,
        head,
        panel_top,
    }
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

    /// **Кеш панели не морозит её содержимое.**
    ///
    /// `Shell` кладёт панель `AnyView::cached` — кеш в GPUI не умолчание, а
    /// запрос, и вопрос «когда он протухает» решает не докстрока, а движок.
    /// Читается это двояко: кадр переиспользуется, если вид не помечен
    /// грязным (`Window::dirty_views`), а `cx.notify()` на ПРЕДКЕ помечает
    /// предка и его предков, но не потомка. Отсюда страх: зовущий, который
    /// положил в панель тонкую обёртку над своим состоянием, увидит её
    /// застывшей.
    ///
    /// Страх снимается опытом, а не чтением — и ЗДЕСЬ ЭТО НЕ ОБОРОТ РЕЧИ.
    /// Довода, объясняющего механизм, у нас нет: я сперва написал, что
    /// `refreshing` взведён на всё поддерево перерисовываемого предка, и
    /// это неверно — оба `mem::replace(&mut window.refreshing, true)`
    /// (`view.rs`) стоят ВНУТРИ кешированной ветки, то есть взводятся лишь
    /// у кешированного предка, а хозяин окна не кеширован. Ошибку нашёл
    /// ревьюер 24.12.2026, разбирая обратную находку.
    ///
    /// Значит так и записываем: ЧТО панель перерисовывается — доказано
    /// двумя пробами ниже; ПОЧЕМУ именно — чтением движка не разобрано.
    /// Сетка тут одна, и это пробы. Кто пойдёт «упрощать» их, опираясь на
    /// довод в комментарии, — упрощать будет нечем.
    ///
    /// Первое утверждение здесь не пассажир: без него проба зеленела бы и
    /// тогда, когда панель не попала в дерево вовсе.
    #[gpui::test]
    fn the_cached_panel_redraws_when_its_host_notifies(cx: &mut gpui::TestAppContext) {
        use gpui::{AppContext, Context, Entity, Render};
        use std::{cell::Cell, rc::Rc};

        struct Blank;
        impl Render for Blank {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
            }
        }

        /// Содержимое панели: считает собственные отрисовки.
        struct Counted(Rc<Cell<usize>>);
        impl Render for Counted {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                self.0.set(self.0.get() + 1);
                div()
            }
        }

        /// Хозяин окна — ровно та раскладка, что у окна коннектора: рейки
        /// нет, панель висячая, содержимое панели отдельной сущностью.
        struct Host {
            work: Entity<Blank>,
            panel: Entity<Counted>,
        }
        impl Render for Host {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                Shell::new(self.work.clone())
                    .panel(self.panel.clone())
                    .panel_mode(PanelMode::Over)
            }
        }

        cx.update(gpui_component::init);
        let drawn = Rc::new(Cell::new(0usize));
        let counter = drawn.clone();
        let (host, cx) = cx.add_window_view(move |_, cx| Host {
            work: cx.new(|_| Blank),
            panel: cx.new(|_| Counted(counter)),
        });
        cx.run_until_parked();

        let first = drawn.get();
        assert!(
            first > 0,
            "содержимое панели не отрисовалось ни разу — значит проба ниже меряет пустоту, а не кеш"
        );

        host.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();

        assert!(
            drawn.get() > first,
            "панель не перерисовалась на извещение хозяина: кеш `Shell` морозит её содержимое, и окно молча показывает вчерашнее состояние"
        );
    }

    /// То же, но извещает САМО СОСТОЯНИЕ, а не хозяин окна.
    ///
    /// Этот случай и описывала находка разбора безопасности: содержимое
    /// панели читает чужую сущность, та меняется и извещает о себе — а
    /// хозяин окна при этом не трогается вовсе. Если бы кеш держался только
    /// на извещении предка, человек видел бы вчерашнее состояние в панели,
    /// и для окна, которое спрашивает разрешение, это не косметика.
    #[gpui::test]
    fn the_cached_panel_redraws_when_the_state_it_reads_notifies(cx: &mut gpui::TestAppContext) {
        use gpui::{AppContext, Context, Entity, Render};
        use std::{cell::Cell, rc::Rc};

        struct Blank;
        impl Render for Blank {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                div()
            }
        }

        struct Flag(bool);

        /// Содержимое панели читает состояние и считает свои отрисовки.
        struct Counted {
            flag: Entity<Flag>,
            drawn: Rc<Cell<usize>>,
        }
        impl Render for Counted {
            fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                self.drawn.set(self.drawn.get() + 1);
                let on = self.flag.read(cx).0;
                div().when(on, |this| this.w_full())
            }
        }

        struct Host {
            work: Entity<Blank>,
            panel: Entity<Counted>,
        }
        impl Render for Host {
            fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
                Shell::new(self.work.clone())
                    .panel(self.panel.clone())
                    .panel_mode(PanelMode::Over)
            }
        }

        cx.update(gpui_component::init);
        let drawn = Rc::new(Cell::new(0usize));
        let counter = drawn.clone();
        let (host, cx) = cx.add_window_view(move |_, cx| {
            let flag = cx.new(|_| Flag(false));
            Host {
                work: cx.new(|_| Blank),
                panel: cx.new(|_| Counted {
                    flag,
                    drawn: counter,
                }),
            }
        });
        cx.run_until_parked();

        let first = drawn.get();
        assert!(
            first > 0,
            "содержимое панели не отрисовалось ни разу — значит проба ниже меряет пустоту, а не кеш"
        );

        let flag = host.read_with(cx, |host, cx| host.panel.read(cx).flag.clone());
        flag.update(cx, |flag, cx| {
            flag.0 = true;
            cx.notify();
        });
        cx.run_until_parked();

        assert!(
            drawn.get() > first,
            "панель не перерисовалась на извещение состояния, которое она читает: на экране осталось вчерашнее, а хозяин окна об изменении не знает и не перерисует"
        );
    }

    #[test]
    fn panel_width_follows_window() {
        // Окно из чертежа даёт ровно чертёжные 338.
        // Сравниваем с допуском: доля даёт дробное число.
        assert!((panel_width(1440.) - 432.).abs() < 0.5);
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
        assert_eq!(r.work, 1440. - RAIL - 338. - PANEL_RESERVE);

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

        // Окно в наименьший размер: середина ровно на полу. Рейка при этом
        // полная - такую и ставит приложение.
        assert_eq!(layout(MIN_WINDOW, Some(RAIL), None).work, FLOOR);
        assert_eq!(min_window(RAIL_MIN), RAIL_MIN + FLOOR);

        // Панели нет - фантомной ширины у середины тоже нет.
        assert_eq!(layout(1000., Some(RAIL), None).work, 1000. - RAIL);
    }

    #[test]
    fn floating_panel_asks_for_no_column() {
        // Широкое окно: панель стоит колонкой и место за собой держит.
        let wide = layout(1440., Some(RAIL), Some(338.));
        assert!(!wide.floats);
        assert_eq!(wide.reserve, 338. + PANEL_RESERVE);

        // Узкое: панель легла поверх и места больше не просит. Пока просила,
        // середина сжималась до 180 px и заголовки рвались по слогам -
        // `floats` считался и не доходил до отрисовки.
        let narrow = layout(900., Some(RAIL), Some(400.));
        assert!(narrow.floats);
        assert_eq!(narrow.reserve, 0.);
        assert_eq!(narrow.work, 900. - RAIL);

        // Панели нет вовсе - нечего и держать.
        assert_eq!(layout(1440., Some(RAIL), None).reserve, 0.);
    }

    #[test]
    fn floating_panel_is_not_wider_than_the_work() {
        // Наименьшее окно: пол панели (400) шире середины (360), и панель
        // наезжала на рейку. Теперь её ширина - место минус отбивка.
        let tight = layout(MIN_WINDOW, Some(RAIL), Some(PANEL_MIN));
        assert!(tight.floats);
        assert_eq!(tight.panel, MIN_WINDOW - RAIL - PANEL_INSET);
        assert!(tight.panel < tight.work);

        // Где места хватает, ширина прежняя.
        let roomy = layout(900., Some(RAIL), Some(PANEL_MIN));
        assert!(roomy.floats);
        assert_eq!(roomy.panel, PANEL_MIN);
    }

    #[test]
    fn head_and_foot_leave_the_floor_alone() {
        // Пол середины — про ширину. Шапка и подпись живут по высоте и её не
        // трогают: это защита от правки, которая свяжет одно с другим.
        let r = layout(1440., Some(RAIL), Some(338.));
        assert_eq!(r.work, 1440. - RAIL - r.reserve);
    }

    #[test]
    fn measure_stretches_but_not_without_end() {
        // Узкое окно: колонка не уже чертёжного пола.
        assert_eq!(measure(400., true), MEASURE_WITH_PANEL);
        // Широкое: тянется долей, а не стоит на месте.
        assert!(measure(800., true) > MEASURE_WITH_PANEL);
        // Развёрнутое на большом экране упирается в потолок.
        assert_eq!(measure(3000., true), MEASURE_WITH_PANEL_MAX);
        assert_eq!(measure(3000., false), MEASURE_MAX);
        // Без панели пол другой.
        assert_eq!(measure(400., false), MEASURE);
    }

    #[test]
    fn over_mode_floats_even_when_the_panel_would_fit() {
        let r = layout_with(1440., None, Some(400.), PanelMode::Over);
        assert!(r.floats, "режим выбран, а не вынужден");
        assert_eq!(r.reserve, 0., "середина держит всю ширину");
    }

    #[test]
    fn fitted_mode_is_what_layout_did_before() {
        assert_eq!(
            layout_with(1440., Some(RAIL), Some(338.), PanelMode::Fitted),
            layout(1440., Some(RAIL), Some(338.))
        );
    }

    #[test]
    fn floating_panel_clamp_also_works_through_layout_with() {
        // Про режим эта проба ничего не говорит: при таких числах панель
        // (600) настолько шире окна (560), что и `Fitted` подвесил бы её
        // тем же путём — `floats` тут одинаков в обоих режимах. Различить
        // их этими числами нельзя в принципе: чтобы отсечка сработала,
        // панель должна быть шире окна без отбивки, а чтобы `Fitted` не
        // подвесил её, она должна влезать колонкой - одновременно не
        // бывает. Проба честная, но стережёт только то, что clamp
        // срабатывает и через новую точку входа `layout_with`.
        //
        // Лист давал панель 400 при пороге 546 — clamp не включался, проба
        // не падала при его снятии. Беру 600: порог реально работает.
        let r = layout_with(560., None, Some(600.), PanelMode::Over);
        assert!(r.panel <= 560. - PANEL_INSET);
    }

    #[test]
    fn head_comes_from_the_theme_not_a_written_in_number() {
        // `head` безусловен нарочно: полоса заголовка есть в обеих
        // компоновках, и от рейки/режима/ширины окна она не зависит -
        // проверка не про рейку, а про то, что число берётся у темы, а не
        // вписано в расчёт отдельной копией.
        let r = layout_with(680., None, Some(400.), PanelMode::Over);
        assert_eq!(r.head, f32::from(TITLE_BAR), "полоса заголовка — height::TITLE_BAR");
    }

    #[test]
    fn the_panel_starts_below_the_head() {
        let r = layout_with(680., None, Some(400.), PanelMode::Over);
        assert_eq!(
            r.panel_top,
            r.head + PANEL_INSET,
            "верх панели — не сама полоса заголовка, а полоса плюс отбивка"
        );
    }

    #[test]
    fn panel_yields_before_content() {
        let p = panel_width(1440.);
        assert!(panel_fits(1440., RAIL, p));
        // Ровно на полу — ещё колонка (с тем же допуском на дробную долю).
        assert!(panel_fits(RAIL + p + FLOOR + 0.5, RAIL, p));
        // Заметно уже — панель ложится поверх.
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
    work_head: Option<AnyView>,
    work_foot: Option<AnyView>,
    rail_width: f32,
    /// Задана вызывающим — иначе считается от ширины окна.
    panel_width: Option<f32>,
    /// Без вызова [`Shell::panel_mode`] — `Fitted`: висячая панель только
    /// вынужденно, прежнее поведение оболочки.
    panel_mode: PanelMode,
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
            work_head: None,
            work_foot: None,
            rail_width: RAIL,
            panel_width: None,
            panel_mode: PanelMode::Fitted,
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

    /// Заголовок раздела с кнопками. Неподвижен: прокручивается перечень под ним.
    pub fn work_head(mut self, head: impl Into<AnyView>) -> Self {
        self.work_head = Some(head.into());
        self
    }

    /// Итоговая подпись под перечнем. Тоже неподвижна — иначе её не видно там,
    /// где она нужнее всего: на разделе, который не влез.
    pub fn work_foot(mut self, foot: impl Into<AnyView>) -> Self {
        self.work_foot = Some(foot.into());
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

    /// Режим висячей панели: вынужденный (`Fitted`, умолчание) или
    /// выбранный (`Over`). Без вызова — прежнее поведение оболочки.
    pub fn panel_mode(mut self, mode: PanelMode) -> Self {
        self.panel_mode = mode;
        self
    }
}

impl RenderOnce for Shell {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let line = cx.theme().border;
        let viewport: f32 = window.viewport_size().width.into();
        let r = layout_with(
            viewport,
            self.rail.is_some().then_some(self.rail_width),
            self.panel
                .is_some()
                .then(|| self.panel_width.unwrap_or_else(|| panel_width(viewport))),
            self.panel_mode,
        );
        let (rail_w, panel_w) = (r.rail, r.panel);
        // `floats` отрисовке больше не нужен: он был условием тени, а теней
        // ящик не держит. До отрисовки он доходит через `reserve` — висячая
        // панель места не просит, и середина не сжимается. Одна мера, один
        // потребитель.
        // Ширина середины — готовая: раскладка уже отняла рейку и место под
        // панель и прижала результат полом (`FLOOR`). У висячей панели место
        // нулевое — колонка берёт всю ширину и живёт по мере «без панели», а
        // панель ложится поверх.
        let measure = measure(r.work, r.reserve > 0.);

        h_flex()
            .size_full()
            .bg(cx.theme().background)
            // Рейка во всю высоту окна, полоса заголовка — правее неё
            // (так в чертеже). Рейка здесь не колонка под заголовком, а борт
            // окна: разделы на ней те же от первого кадра до последнего.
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
            .child(v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .when_some(self.chrome, |this, chrome| {
                // Высота полосы заголовка — факт, который считает раскладка
                // (`r.head`), а не свойство переданного вида: вызывающий
                // отвечает за содержимое, не за высоту строки, иначе у
                // одного факта два носителя, и завтра они разойдутся молча.
                this.child(
                    div()
                        .flex_shrink_0()
                        .w_full()
                        .h(px(r.head))
                        .child(chrome),
                )
            })
            .child(
                // Работа и панель делят остаток. `min_w_0` обязателен: без него
                // длинная строка внутри распирает колонку, и панель уезжает.
                h_flex()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(
                        v_flex()
                            .relative()
                            .flex_1()
                            .min_w(px(FLOOR))
                            .h_full()
                            .child(
                                v_flex()
                                    .w_full()
                                    .max_w(px(measure + GUTTER * 2.))
                                    // Колонка всегда по центру свободного
                                    // места: место под панель середина уже
                                    // отвела, и прижатая влево колонка
                                    // оставляла бы провал между ней и панелью.
                                    .mx_auto()
                                    .px(px(GUTTER))
                                    .flex_1()
                                    .min_h_0()
                                    .when_some(self.work_head, |this, head| {
                                        // Та же отбивка сверху, что у висячей
                                        // панели: иначе заголовок раздела и
                                        // заголовок панели стоят на разной
                                        // высоте, и горизонт разъезжается.
                                        //
                                        // **Под висячую панель заголовок не
                                        // заезжает.** Середина при висячей
                                        // панели берёт всю ширину нарочно
                                        // (см. `measure` выше), и панель
                                        // ложится на её правую часть.
                                        // Перечню это не вредит — его читают
                                        // слева, — а вот заголовок держит
                                        // действие, прижатое к ПРАВОМУ краю
                                        // («+ новая запись»), и оно уезжало
                                        // под панель целиком. Поймал владелец
                                        // 25.12.2026 на «плюсе» 1c-connect:
                                        // карточка открыта — добавить нечем.
                                        //
                                        // Поэтому у заголовка своё правое
                                        // поле, ровно в занятую панелью
                                        // ширину. Закрылась панель — поле
                                        // ушло вместе с ней.
                                        this.child(
                                            div()
                                                .flex_shrink_0()
                                                .pt(px(PANEL_INSET))
                                                .px(px(ROW_PAD))
                                                .when(r.floats, |this| {
                                                    this.pr(px(r.panel + PANEL_INSET + ROW_PAD))
                                                })
                                                .child(head),
                                        )
                                    })
                            // Прокручивается только перечень. `min_h_0`
                            // обязателен: без него колонка растёт по
                            // содержимому, и прокрутка не включается никогда.
                            .child(
                                // Полоса прокрутки обязательна: без неё
                                // перечень обрывается у нижнего края, и что
                                // ниже есть ещё, видно только по срезанной
                                // строке.
                                //
                                // Место ей отводится в правом поле колонки:
                                // область прокрутки вынесена в поле
                                // отрицательным отступом и возвращена
                                // внутренним. Полоса рисуется по правому краю
                                // области, то есть в поле, а не на значениях.
                                crate::Scroll::new("work").child(self.work),
                            )
                            .when_some(self.work_foot, |this, foot| {
                                        this.child(
                                            div()
                                                .flex_shrink_0()
                                                .h(px(FOOT_HEIGHT))
                                                .px(px(ROW_PAD))
                                                .flex()
                                                .items_center()
                                                .child(foot),
                                        )
                                    }),
                            )
                            .when_some(self.menu, |this, menu| {
                                this.child(div().absolute().top_0().right_0().child(menu))
                            })
                            // Место под панель середина отдаёт не разом, а тем
                            // же движением, что и сама панель: колонка стоит
                            // по центру свободного места, и мгновенный отъём
                            // 424 px сдвигал бы её на 212 одним кадром.
                            //
                            // Кривая и длительность те же, что у панели, и
                            // начинаются оба в одном кадре — поэтому идут
                            // вместе без общего состояния. Закрывается всё
                            // разом: обратного движения у исчезающего органа
                            // нет, и оба возвращаются одним кадром.
                            .map(|column| {
                                let reserve = r.reserve;
                                if reserve <= 0. {
                                    return column.into_any_element();
                                }
                                column
                                    .with_animation(
                                        "work-shift",
                                        Animation::new(Duration::from_millis(180))
                                            .with_easing(ease_out_quint()),
                                        move |this, delta| this.pr(px(reserve * delta)),
                                    )
                                    .into_any_element()
                            }),
                    )
                    .when_some(self.panel, |this, panel| {
                        // Панель висячая: прижата к правому краю, отбита сверху
                        // и снизу, скруглена слева и без правой рамки
                        // (`mock-ui.css`, `.float`). Колонкой в край она
                        // выглядит приклеенной.
                        this.child(
                            div()
                                .absolute()
                                .top(px(PANEL_INSET))
                                .bottom(px(PANEL_INSET))
                                .right_0()
                                .w(px(panel_w))
                                // Мышь сквозь панель не проходит. Висячая
                                // панель лежит ПОВЕРХ раздела, но залитый
                                // прямоугольник в GPUI сам по себе мыши не
                                // держит: щелчок уходил насквозь, и под
                                // панелью срабатывали чипы раздела —
                                // человек жал по пустому месту панели и
                                // менял то, чего не видит.
                                //
                                // `occlude` — это `HitboxBehavior::BlockMouse`
                                // у самой коробки: он гасит всё, что ниже по
                                // порядку попадания, а не только нажатие, —
                                // и наведение, и прокрутку. Гасить нажатие
                                // вручную (`stop_propagation`) здесь мало:
                                // подсветка под панелью всё равно ходила бы
                                // за мышью.
                                .occlude()
                                .bg(cx.theme().popover)
                                .border_1()
                                .border_r_0()
                                .border_color(line)
                                .rounded_l(cx.theme().radius_lg)
                                // Что панель легла ПОВЕРХ раздела, говорит
                                // её край, а не тень. Тень тут стоила дорого
                                // и не по делу: в GPUI она отдельный примитив
                                // со своим размытием (`Primitive::Shadow`), а
                                // рамка входит в сам прямоугольник
                                // (`Quad::border_widths`) и не стоит ничего
                                // сверх. По RDP на терминальном сервере без
                                // карты размытая полоса поверх половины окна
                                // перерисовывается и жмётся каждый кадр —
                                // ровно то, чего там быть не должно.
                                //
                                // Решение владельца 24.12.2026: теней в ящике
                                // не держим.
                                .child(panel.cached(column(panel_w)))
                                // Выход панели: выезжает из-за правого края и
                                // проявляется. Появись она разом — человек не
                                // понимает, откуда она взялась и что закроет.
                                //
                                // Движение одно и короткое: 180 мс с
                                // замедлением к концу. Длиннее — и его начнут
                                // ждать; с разгоном в начале — и оно будет
                                // казаться вязким.
                                //
                                // `with_animation` сам уважает `reduce_motion`:
                                // кому движение мешает, тот увидит панель
                                // сразу на месте.
                                .with_animation(
                                    "panel-in",
                                    Animation::new(Duration::from_millis(180))
                                        .with_easing(ease_out_quint()),
                                    move |this, delta| {
                                        this.right(px(-panel_w * (1. - delta)))
                                            .opacity(delta)
                                    },
                                ),
                        )
                                        }),
            ))
    }
}
