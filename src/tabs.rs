//! Вкладки: важные в полосе, прочие под кнопкой со значком.
//!
//! Вкладок у окна бывает больше, чем влезает в полосу заголовка, и они не
//! равны по весу: в одни ходят постоянно, в другие — раз в месяц. Полоса
//! несёт важные, остальные уходят под кнопку со значком («бутерброд»), по
//! нажатию на которую их показывает меню.
//!
//! **Кто важен, решает ЗОВУЩИЙ, а не орган.** Это не замер ширины: что важно,
//! знает приложение. Орган получает список с пометкой «эта под бутерброд» и
//! рисует; мерить и решать за приложение — не его дело.
//!
//! **Открытая спрятанная вкладка СТОИТ В ПОЛОСЕ, ПОСЛЕДНЕЙ** (решения
//! владельца 24.12.2026). Пока она текущая, её видно за важными и она
//! подсвечена; ушли с неё — спряталась обратно. Довод первый: полоса отвечает
//! на вопрос «где я и куда можно», и полоса, которая молчит о том, где человек
//! сейчас, лжёт умолчанием. Довод второй, он и решил место: вкладка встаёт в
//! КОНЕЦ, а не на своё место в общем порядке, — иначе важные дёргались бы
//! вправо и влево при каждом заходе в спрятанную. Важные стоят неподвижно,
//! двигается только хвост.
//!
//! **В меню её при этом нет.** Пока вкладка стоит в полосе, бутерброд говорит
//! «что ещё», а не повторяет то, что и так видно: одно и то же место за раз
//! одно.
//!
//! **Бутерброд стоит ПЕРЕД вкладками** (решение владельца 24.12.2026) —
//! сразу за стрелками хода, у левого края полосы. Значок у него три
//! горизонтальные черты (`icons/menu.svg`), а не три точки: точки в этом ящике
//! значат «прочие действия над предметом» (`Menu` по умолчанию, ⋮ панели), и
//! занимать их вторым смыслом нельзя.
//!
//! **Открытая вкладка поднята над полосой листом.** Она залита `tab.active`
//! — он светлее и заголовка, и середины окна — на всю высоту заголовка: над
//! ней фона нет вовсе. Цвет середины ей давали 24.12.2026, чтобы лист
//! смыкался с тем, что под полосой, и отвергли вместе с перевёрнутой фигурой:
//! вкладка переставала быть видна как поднятая. Края срезаны по обоим бокам, ВЕРХОМ НАРУЖУ:
//! трапецией, как вкладки рисовали в старых списках. Один срез давал фигуре
//! направление, которого у раздела нет. Перевёрнутую — низом наружу, как в
//! нынешних обозревателях — смотрели 24.12.2026 и отвергли: в нашей полосе
//! она читалась хуже. Стоят вкладки вплотную — их верхние края сходятся, и
//! полоса читается списком, а не набором отдельных плашек.
//!
//! Обводки у клина нет. Рамку GPUI умеет рисовать только по прямоугольнику
//! (`Quad::border_widths`), а наклонный край ею не выразить вовсе — клин
//! рисуется путём (`PathBuilder` и `Window::paint_path`), и это единственное
//! место в ящике, где фигура не прямоугольник.
//!
//! **Полосу рисуем сами, а не берём у набора.** У вкладок набора тень есть и
//! у выбранной (`shadow_xs`), и у самой полосы (`raised_shadow`), а погасить
//! её нечем. Теней ящик не держит: в GPUI тень — отдельный примитив со своим
//! размытием, и по RDP на терминальном сервере без карты она дорога ни за
//! что. Своя полоса — это ещё и наш вид, а не чужой.
//!
//! Номер, который орган отдаёт наружу, — это место вкладки в том порядке, в
//! каком их дали. Он не зависит от того, где вкладка нарисована сейчас, и
//! потому зовущему не надо пересчитывать ничего при переходах.

use gpui::{
    canvas, div, point, prelude::FluentBuilder, px, App, ElementId, InteractiveElement,
    IntoElement, MouseButton, ParentElement, PathBuilder, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, Window,
};
use gpui_component::{h_flex, ActiveTheme};
use std::rc::Rc;

/// `crate::Handler` сюда не годится — он под `&ClickEvent`, а вкладкам нужно
/// отдать номер. Свой алиас, как у свича в `chip.rs`.
type SelectHandler = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// Ширина среза у каждого бока открытой вкладки.
///
/// Двенадцать точек при высоте полосы 44 — это около 15° к вертикали. Сперва
/// стояло 25 (тридцать градусов) и только слева: фигура читалась стрелкой, а
/// не вкладкой. Срез с обеих сторон и вдвое короче даёт трапецию — ту самую,
/// какой вкладки рисовали в старых списках.
const SLANT: f32 = 12.;

/// Скругление нижних углов трапеции. Острый угол на срезе выглядит
/// обломанным; на семи точках он читается намеренным, а не сбитым.
const RADIUS: f32 = 7.;

/// На сколько трапеция открытой вкладки вылезает за свою коробку.
///
/// Она забирает место у соседей ФИГУРОЙ, а раскладка при этом не меняется
/// вовсе: подписи всех вкладок стоят там же, где стояли. Двигать их значило
/// бы гонять текст по полосе при каждом щелчке — а просили выделение, а не
/// перестановку.
///
/// У крайней вкладки в край блока фигура не лезет: там соседа нет, и забирать
/// не у кого.
///
/// Соседям это ничего не ломает: неактивная вкладка фигуры не рисует вовсе,
/// у неё только слово, и подойти к краю оно может ближе.
const BREATH: f32 = 7.;

struct Item {
    label: SharedString,
    /// Чем раздел занят — второй строкой в меню. Есть только у спрятанных: в
    /// полосе подписи не нужны, там имена на виду и привычны.
    note: Option<SharedString>,
    /// Под бутербродом ли вкладка. Ставит зовущий: см. докстроку модуля.
    hidden: bool,
    /// Счёт на вкладке: сколько там чего-то ждёт. `None` — счёта нет вовсе.
    ///
    /// Ноль и отсутствие — РАЗНОЕ. «0» говорит «я считал, и там пусто»;
    /// пустота говорит «я не считал». Решает зовущий, что из этого правда.
    count: Option<usize>,
}


/// Трапеция вкладки: верх шире низа, нижние углы скруглены.
///
/// Одна фигура на двоих — и на открытую вкладку, и на подложку всего блока:
/// иначе край блока был бы отвесным там, где вкладка срезана, и блок перестал
/// бы читаться как лоток под эти самые вкладки.
///
/// Скругление идёт квадратичной кривой, где опорная точка — сам угол: так
/// кривая касается обеих сторон, и стык не виден.
fn trapezoid(bounds: gpui::Bounds<gpui::Pixels>, slant: f32, radius: f32) -> Option<gpui::Path<gpui::Pixels>> {
    let (x, y) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    if w <= slant * 2. + radius * 2. {
        return None;
    }
    // Единичный вектор вдоль бокового среза, снизу вверх.
    let len = (slant * slant + h * h).sqrt();
    let (ux, uy) = (slant / len, -h / len);

    let bl = (x + slant, y + h);
    let br = (x + w - slant, y + h);

    let mut path = PathBuilder::fill();
    path.move_to(point(px(x), px(y)));
    path.line_to(point(px(x + w), px(y)));
    // Правый срез: не доходя до угла, уходим кривой на нижнюю сторону.
    path.line_to(point(px(br.0 + ux * radius), px(br.1 + uy * radius)));
    path.curve_to(
        point(px(br.0 - radius), px(br.1)),
        point(px(br.0), px(br.1)),
    );
    path.line_to(point(px(bl.0 + radius), px(bl.1)));
    path.curve_to(
        point(px(bl.0 - ux * radius), px(bl.1 + uy * radius)),
        point(px(bl.0), px(bl.1)),
    );
    path.close();
    path.build().ok()
}

#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    items: Vec<Item>,
    current: usize,
    on_select: Option<SelectHandler>,
}

impl Tabs {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            current: 0,
            on_select: None,
        }
    }

    /// Важная вкладка: стоит в полосе всегда.
    pub fn tab(mut self, label: impl Into<SharedString>) -> Self {
        self.items.push(Item {
            label: label.into(),
            note: None,
            hidden: false,
            count: None,
        });
        self
    }

    /// Прочая вкладка: живёт под бутербродом, а в полосу выходит, пока она
    /// текущая.
    ///
    /// Подпись обязательна, и это не придирка: под бутерброд уходят разделы,
    /// в которые ходят редко, и одного имени там мало. В полосе подписей нет
    /// — там имена на виду и привычны.
    pub fn more(
        mut self,
        label: impl Into<SharedString>,
        note: impl Into<SharedString>,
    ) -> Self {
        self.items.push(Item {
            label: label.into(),
            note: Some(note.into()),
            hidden: true,
            count: None,
        });
        self
    }

    /// Счёт на вкладке: сколько там чего-то ждёт человека.
    ///
    /// `at` — место вкладки в том порядке, в каком их давали, той же мерой,
    /// что и у [`Tabs::current`]. Счёт стоит отдельным зовом, а не доводом
    /// [`Tabs::tab`], потому что он меняется на каждой отрисовке, а имя
    /// вкладки — никогда.
    ///
    /// Цветного пятна у счёта нет: число говорит числом. Пятно на вкладке
    /// кричало бы громче самой вкладки, а вкладка — главный ход по окну.
    pub fn count(mut self, at: usize, count: usize) -> Self {
        debug_assert!(
            at < self.items.len(),
            "счёт поставлен вкладке {at}, а их всего {} — число не покажется нигде; вкладки считаются с нуля, в том порядке, в каком их давали",
            self.items.len()
        );
        if let Some(item) = self.items.get_mut(at) {
            item.count = Some(count);
        }
        self
    }

    /// Какая вкладка открыта — её место в том порядке, в каком их дали.
    /// Ставит зовущий: орган своего состояния не держит.
    pub fn current(mut self, current: usize) -> Self {
        self.current = current;
        self
    }

    /// Выбрали вкладку. Орган отдаёт её место в исходном порядке.
    pub fn on_select(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Что стоит в полосе: важные в своём порядке, а за ними — текущая
    /// спрятанная, если она открыта.
    ///
    /// Хвостом, а не на своём месте: иначе важные дёргались бы при каждом
    /// заходе в спрятанную вкладку.
    ///
    /// Отдаёт МЕСТА в исходном порядке, а не подписи: по ним зовущий и узнаёт,
    /// что выбрали, и ему не нужно знать, где вкладка нарисована.
    pub fn strip(&self) -> Vec<usize> {
        let mut strip: Vec<usize> = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| !item.hidden)
            .map(|(i, _)| i)
            .collect();
        if self.items.get(self.current).is_some_and(|item| item.hidden) {
            strip.push(self.current);
        }
        strip
    }

    /// Что под бутербродом: спрятанные, кроме той, что сейчас стоит в полосе.
    pub fn under_more(&self) -> Vec<usize> {
        self.items
            .iter()
            .enumerate()
            .filter(|(i, item)| item.hidden && *i != self.current)
            .map(|(i, _)| i)
            .collect()
    }
}

impl RenderOnce for Tabs {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        // **Орган берут целиком** — см. тот же довод у `Leaf` в `tree.rs`:
        // поле задано, обработчика нет, и орган молча рисует то, что человек
        // примет за работающее. В выпускной сборке проверки нет.
        debug_assert!(
            self.on_select.is_some(),
            "у вкладок нет on_select: полоса нарисуется и не переключит ничего, а в режиме «поверх» это единственная навигация окна"
        );
        let strip = self.strip();
        let under_more = self.under_more();
        let t = cx.theme();
        let on_select = self.on_select;
        let more_id = ElementId::from((self.id.clone(), "more"));

        h_flex()
            // Полоса во всю высоту заголовка, и вкладки тянутся по ней: клин
            // открытой обязан дойти до самого верха, иначе над ним останется
            // полоска фона и лист перестанет читаться поднявшимся.
            .h_full()
            .items_stretch()
            // Нажатие не уходит выше: полоса заголовка окна ставит «тащить
            // окно» на нажатие в любом своём месте и трогается с первым же
            // движением мыши. Без этого вкладку нажать нельзя — дрогнувшая
            // рука уводит окно. Кнопки ящика со своим нажатием гасят его
            // сами, а вкладки набора и триггер меню за себя постоять не
            // могут: за них это делает полоса.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .when(!under_more.is_empty(), |this| {
                let mut menu = crate::Menu::new(more_id.clone())
                    .width(px(220.))
                    .trigger(
                        crate::IconButton::bare((more_id, "glyph"), "icons/menu.svg")
                            .tooltip("Ещё вкладки"),
                    );
                for at in under_more {
                    let label = self.items[at].label.clone();
                    let note = self.items[at].note.clone().unwrap_or_default();
                    let handler = on_select.clone();
                    menu = menu.item_note(label, note, move |window, cx| {
                        if let Some(handler) = &handler {
                            handler(&at, window, cx);
                        }
                    });
                }
                this.child(div().flex().items_center().child(menu))
            })
            .child(
                // Блок вкладок виден на полосе: у него своя подложка
                // (`tab_bar`, на тон темнее заголовка). Без неё неактивные
                // вкладки сливались с фоном, и список переставал читаться
                // списком — оставались слова, висящие в полосе.
                h_flex()
                    .h_full()
                    .items_stretch()
                    .relative()
                    // Подложка блока — та же трапеция, только во всю его
                    // ширину: ровный край рядом со срезанными вкладками
                    // читался бы чужой плашкой под ними.
                    .child({
                        let ground = t.tab_bar;
                        canvas(
                            |_, _, _| (),
                            move |bounds, _, window, _| {
                                if let Some(path) = trapezoid(bounds, SLANT, RADIUS) {
                                    window.paint_path(path, ground);
                                }
                            },
                        )
                        .absolute()
                        .inset_0()
                    })
                    .children(
                    strip.iter().enumerate().map(|(place, at)| {
                let at = *at;
                let label = self.items[at].label.clone();
                let count = self.items[at].count;
                let handler = on_select.clone();
                let current = at == self.current;
                // Воздух открытая забирает ФИГУРОЙ, а не раскладкой: её
                // трапеция вылезает за свою коробку на `BREATH` в ту сторону,
                // где есть сосед. Подписи при этом не трогаются вовсе —
                // гуляющий по полосе текст и был бы тем дёрганьем, от
                // которого мы уходим.
                let has_left = place > 0;
                let has_right = place + 1 < strip.len();
                let grow_left = if has_left { BREATH } else { 0. };
                let grow_right = if has_right { BREATH } else { 0. };
                // Крайней вкладке забирать не у кого, и с краю блока фигура
                // не растёт. Чтобы слово всё равно стояло посередине своей
                // трапеции, недостающий воздух ей дают полем — и дают
                // ВСЕГДА, не только открытой: иначе ширина блока менялась бы
                // при переходе на крайнюю.
                let pad_left = SLANT + 1. + if has_left { 0. } else { BREATH };
                let pad_right = SLANT + 1. + if has_right { 0. } else { BREATH };
                // Открытая вкладка светлее всей полосы (`tab.active`): так
                // виден лист, поднятый над остальными.
                let fill = t.tab_active;
                div()
                    .id(("tab", place))
                    .relative()
                    .h_full()
                    .flex()
                    .items_center()
                    // Поля по бокам больше среза: иначе буквы налезали бы на
                    // наклонные края. Больше ровно настолько, чтобы вкладки
                    // стояли плотно — разнесённые читаются как отдельные
                    // кнопки, а не как список.
                    .pl(px(pad_left))
                    .pr(px(pad_right))
                    .text_sm()
                    .cursor_pointer()
                    .tab_index(0)
                    .when(!current, |this| this.text_color(t.tab_foreground))
                    .when(current, |this| this.text_color(t.tab_active_foreground))
                    .when(current, |this| {
                        this.child(
                            canvas(
                                |_, _, _| (),
                                move |bounds, _, window, _| {
                                    if let Some(path) = trapezoid(bounds, SLANT, RADIUS) {
                                        window.paint_path(path, fill);
                                    }
                                },
                            )
                            .absolute()
                            .top_0()
                            .bottom_0()
                            .left(px(-grow_left))
                            .right(px(-grow_right)),
                        )
                    })
                    .child(label)
                    .children(count.map(|count| {
                        gpui::div()
                            .pl(px(6.))
                            .font_family(crate::theme::MONO)
                            .text_size(crate::theme::size::NOTE)
                            // Открытая вкладка говорит счёт в полную силу, у
                            // прочих он приглушён: иначе ряд чисел перебивал
                            // собой имена разделов, ради которых полоса и
                            // стоит.
                            .when(!current, |this| this.opacity(0.7))
                            .child(count.to_string())
                    }))
                    .on_click(move |_, window, cx| {
                        if let Some(handler) = &handler {
                            handler(&at, window, cx);
                        }
                    })
                    }),
                ),
            )
    }
}

#[cfg(test)]
mod tests {
    /// Счёт ложится на названную вкладку и ни на какую другую.
    ///
    /// Мера места у счёта та же, что у `current`, — место в исходном порядке,
    /// а не в полосе. Полоса прячет часть вкладок под бутерброд, и считать по
    /// ней значило бы отдавать счёт соседу всякий раз, как что-то спрячется.
    #[test]
    fn the_count_lands_on_the_named_tab() {
        let tabs = super::Tabs::new("t")
            .tab("Связь")
            .more("Журнал", "что происходило")
            .tab("Правка")
            .count(1, 7);
        let counts: Vec<_> = tabs.items.iter().map(|item| item.count).collect();
        assert_eq!(counts, vec![None, Some(7), None]);
    }

    /// Ноль — это счёт, а не его отсутствие: «я считал, и там пусто».
    #[test]
    fn zero_is_a_count_and_not_its_absence() {
        let tabs = super::Tabs::new("t").tab("Журнал").count(0, 0);
        assert_eq!(tabs.items[0].count, Some(0));
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "счёт поставлен вкладке 3, а их всего 2")]
    fn a_count_for_a_tab_that_is_not_there_is_a_caller_mistake() {
        let _ = super::Tabs::new("t").tab("Связь").tab("Правка").count(3, 1);
    }

    use super::*;

    fn five() -> Tabs {
        Tabs::new("t")
            .tab("Связь")
            .tab("Разрешения")
            .more("Инструменты", "проверки и починка")
            .more("Журнал", "что происходило")
            .more("Настройки", "вид, комплект, прочее")
    }

    #[test]
    fn the_strip_carries_the_important_ones_while_the_rest_hide() {
        let t = five().current(0);
        assert_eq!(
            t.strip(),
            vec![0, 1],
            "важные стоят в полосе всегда, прочие под бутербродом: иначе полоса не влезает в заголовок"
        );
        assert_eq!(
            t.under_more(),
            vec![2, 3, 4],
            "прочие ждут под кнопкой: открыть их можно, а место они не занимают"
        );
    }

    #[test]
    fn the_open_hidden_tab_stands_in_the_strip() {
        let t = five().current(3);
        assert_eq!(
            t.strip(),
            vec![0, 1, 3],
            "полоса, молчащая о том, где человек сейчас, лжёт умолчанием: открытая спрятанная выходит в полосу"
        );
    }

    #[test]
    fn the_hidden_tab_comes_last_so_the_important_ones_stay_put() {
        assert_eq!(
            five().current(2).strip(),
            vec![0, 1, 2],
            "спрятанная встаёт хвостом, а не на своё место: иначе важные дёргались бы при каждом заходе в неё"
        );
        assert_eq!(
            five().current(4).strip(),
            vec![0, 1, 4],
            "и хвост один: за важными стоит ровно та спрятанная, что открыта"
        );
    }

    #[test]
    fn the_tab_that_stands_in_the_strip_leaves_the_menu() {
        let t = five().current(3);
        assert_eq!(
            t.under_more(),
            vec![2, 4],
            "бутерброд говорит «что ещё», а не повторяет видимое: одно и то же место за раз одно"
        );
    }

    #[test]
    fn without_hidden_tabs_there_is_no_sandwich_at_all() {
        let t = Tabs::new("t").tab("Связь").tab("Разрешения").current(1);
        assert!(
            t.under_more().is_empty(),
            "пустая кнопка обещала бы разделы, которых нет"
        );
    }
}
