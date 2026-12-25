//! Меню по трём точкам: действия, которых не должно быть на виду.
//!
//! В чертеже (`mock-ui.css`, `.menu`) это коробка на подложке панели со
//! скруглением 8 и тенью, пункты 13,5 px с полями 7/10, разрушительный —
//! цветом беды. Разделитель между родами действий — волосяная линия.
//!
//! Всплывание, закрытие по щелчку мимо и по Esc берём у набора
//! (`Popover`): это поведение окна, а не наше украшение, и писать его
//! заново значит переписывать его неправильно.
//!
//! Правило из спеки: троеточие показывают только там, где меню есть.
//! Пустая кнопка обещает действия, которых нет, — поэтому [`Menu`] не
//! умеет быть пустым: нет пунктов, нет и органа.

use gpui::{
    div, prelude::FluentBuilder, px, App, ElementId, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window,
};
use gpui_component::{popover::Popover, v_flex, ActiveTheme};
use std::rc::Rc;

type Act = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone)]
enum Item {
    /// Обычное действие.
    Act {
        label: SharedString,
        /// Вторая строка: чем раздел занят. Нужна там, где имя само за себя
        /// не говорит — а под бутербродом лежат как раз такие.
        note: Option<SharedString>,
        danger: bool,
        /// Нынешний выбор: отмечается галочкой справа.
        current: bool,
        on_click: Act,
    },
    /// Волосяная линия между родами действий.
    Line,
}

/// Куда всплывать. Меню по трём точкам раскрывается вниз, список площадок
/// внизу рейки — вверх: иначе он уйдёт за край окна.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Side {
    Down,
    Up,
}

/// К какому краю кнопки прижато меню.
///
/// Меню растёт из кнопки, а не висит рядом (см. [`Menu`]), и значит у него
/// есть сторона примыкания и по горизонтали тоже. Кнопка у ЛЕВОГО края своего
/// ряда роняет меню вправо, кнопка у правого — влево: иначе меню уедет за край
/// окна, и набор его всё равно отразит, но уже без нашего среза угла.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Left,
    Right,
}

/// Спуск по умолчанию — троеточие; но меню открывает и ряд «кто и где», и
/// любая другая кнопка, поэтому спуск — это род.
#[derive(IntoElement)]
pub struct Menu<T = crate::IconButton>
where
    T: gpui_component::Selectable + IntoElement + 'static,
{
    id: ElementId,
    /// Под счётчиком ссылок: содержимое всплывашки строится заново на каждом
    /// кадре, пока она открыта, а замыкание набора — `Fn`, не `FnOnce`.
    items: Rc<Vec<Item>>,
    side: Side,
    edge: Edge,
    trigger: T,
    width: Option<gpui::Pixels>,
}

impl Menu<crate::IconButton> {
    pub fn new(id: impl Into<ElementId>) -> Self {
        let id = id.into();
        let trigger =
            crate::IconButton::bare((id.clone(), "dots"), "icons/ellipsis-vertical.svg")
                .tooltip("Ещё");
        Self {
            id,
            items: Rc::new(Vec::new()),
            side: Side::Down,
            edge: Edge::Left,
            trigger,
            width: None,
        }
    }
}

impl<T> Menu<T>
where
    T: gpui_component::Selectable + IntoElement + 'static,
{
    /// Всплывать вверх: так открывается список площадок внизу рейки.
    pub fn up(mut self) -> Self {
        self.side = Side::Up;
        self
    }

    /// Свой спуск вместо троеточия: ряд, кнопка, что угодно, что умеет
    /// показать себя нажатым, пока открыто то, что оно открыло.
    pub fn trigger<U>(self, trigger: U) -> Menu<U>
    where
        U: gpui_component::Selectable + IntoElement + 'static,
    {
        Menu {
            id: self.id,
            items: self.items,
            edge: self.edge,
            side: self.side,
            trigger,
            width: self.width,
        }
    }

    /// Своя ширина. По умолчанию чертёжные 214.
    /// Меню прижато ПРАВЫМ краем к кнопке и растёт влево.
    ///
    /// Для кнопки у правого края ряда — ⋮ в шапке панели и подобных: слева от
    /// неё место есть, справа его нет.
    pub fn right(mut self) -> Self {
        self.edge = Edge::Right;
        self
    }

    pub fn width(mut self, width: gpui::Pixels) -> Self {
        self.width = Some(width);
        self
    }

    /// Выбор: пункт с отметкой у нынешнего. Так устроен список площадок —
    /// он не делает, а переключает, и человек должен видеть, где он сейчас.
    pub fn choice(
        mut self,
        label: impl Into<SharedString>,
        current: bool,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Rc::make_mut(&mut self.items).push(Item::Act {
            label: label.into(),
            note: None,
            danger: false,
            current,
            on_click: Rc::new(on_click),
        });
        self
    }

    /// Пункт с подстрокой: имя сверху, чем занят — снизу приглушённым.
    ///
    /// Заводится там, где одного имени мало. Под бутербродом вкладок лежат
    /// именно такие разделы: в них ходят редко, и имя человек узнаёт не сразу.
    pub fn item_note(
        mut self,
        label: impl Into<SharedString>,
        note: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Rc::make_mut(&mut self.items).push(Item::Act {
            label: label.into(),
            note: Some(note.into()),
            danger: false,
            current: false,
            on_click: Rc::new(on_click),
        });
        self
    }

    pub fn item(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Rc::make_mut(&mut self.items).push(Item::Act {
            label: label.into(),
            note: None,
            danger: false,
            current: false,
            on_click: Rc::new(on_click),
        });
        self
    }

    /// Разрушительное действие: цветом беды и, по чертежу, последним.
    pub fn danger(
        mut self,
        label: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Rc::make_mut(&mut self.items).push(Item::Act {
            label: label.into(),
            note: None,
            danger: true,
            current: false,
            on_click: Rc::new(on_click),
        });
        self
    }

    pub fn line(mut self) -> Self {
        Rc::make_mut(&mut self.items).push(Item::Line);
        self
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

impl<T> RenderOnce for Menu<T>
where
    T: gpui_component::Selectable + IntoElement + 'static,
{
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        // **Нет пунктов — нет и органа.** Докстрока модуля обещала это с
        // рождения, а отрисовка не проверяла: меню, собранное в цикле по
        // пустому перечню, давало кнопку со значком и пустую всплывашку.
        // Единственным, кто фильтровал, был `Panel::menu` — то есть один
        // потребитель из пяти.
        if self.items.is_empty() {
            return gpui::Empty.into_any_element();
        }
        let items = self.items.clone();
        let width = self.width.unwrap_or(px(214.));
        let trigger = self.trigger;
        let side = self.side;
        let edge = self.edge;

        Popover::new(self.id)
            .anchor(match (self.side, edge) {
                (Side::Down, Edge::Left) => gpui::Anchor::TopLeft,
                (Side::Down, Edge::Right) => gpui::Anchor::TopRight,
                (Side::Up, Edge::Left) => gpui::Anchor::BottomLeft,
                (Side::Up, Edge::Right) => gpui::Anchor::BottomRight,
            })
            // Зазора между кнопкой и меню нет: у набора он складывается из
            // своего отступа (четверть кегля) и `top_1` подложки. Отрицательный
            // отступ их гасит, и меню встаёт вплотную к тому, что его вызвало.
            .offset(px(-4.))
            // Поверхность рисуем СВОЮ. У набора она своя (`popover_style` и
            // поля `p_3`), и меню от этого выглядит чужим: отступы вдвое
            // шире наших, скругление и тень не из нашего файла темы. Своя
            // поверхность — это и есть то, ради чего ящик существует: вид у
            // всплывающего меню обязан быть тот же, что у панели и карточки.
            .appearance(false)
            .trigger(trigger)
            .content(move |_, _, cx| {
                let t = cx.theme();
                let line = t.border;
                v_flex()
                    .min_w(width)
                    .bg(t.popover)
                    // Обводка есть, и она общая с кнопкой. Без неё меню
                    // пропадает там, где подложка под ним того же цвета, что
                    // и оно само: на панели (`popover`) белое ложилось на
                    // белое и исчезало. Цветом эту беду не вылечить — цвет
                    // подложки меню не знает, — а обводка держит на любой.
                    //
                    // Кнопка при открытом меню обводится с трёх сторон, меню
                    // со своих, и вместе они читаются как ярлык с листом:
                    // контур обходит обоих, а цвет у них один.
                    .border_color(t.border)
                    .border_l_1()
                    .border_r_1()
                    .map(|this| match side {
                        Side::Down => this.border_b_1(),
                        Side::Up => this.border_t_1(),
                    })
                    // Верхний контур — не рамкой, а отрезком: рамка прошла бы
                    // СКВОЗЬ кнопку (замер по снимку живого окна: линия цвета
                    // `border` видна и левее кнопки, и под ней), и форма
                    // распалась бы на две коробки. Отрезок обрывается у
                    // кнопки, и контур обходит обоих как ярлык с листом.
                    //
                    // Ширина выреза — коробка значка (`GLYPH_BOX`): столько
                    // занимает кнопка, которую `Menu` ставит сам. Чужой
                    // триггер иной ширины вырез не подгонит — у него и шва
                    // такого нет.
                    .when(side == Side::Down, |this| {
                        this.child(
                            gpui_component::h_flex()
                                .w_full()
                                .h(px(1.))
                                .when(edge == Edge::Left, |this| this.flex_row_reverse())
                                .child(div().h_full().flex_1().bg(t.border))
                                // Вырез ровно под кнопку — её коробка, и
                                // ничего сверх: рамка у кнопки рисуется
                                // ВНУТРИ коробки, прибавлять её ширину не
                                // надо. Шире — в контуре зияет щель, у́же —
                                // линия лезет под кнопку.
                                //
                                // Замер по снимку живого окна (экран 125 %):
                                // вырез 40 физических точек против кнопки в
                                // 36 — те самые две точки рамки с каждой
                                // стороны, посчитанные дважды.
                                .child(div().h_full().w(crate::theme::height::GLYPH_BOX)),
                        )
                    })
                    // Меню ВВЕРХ примыкает низом, и выреза там нет: вверх в
                    // ящике открывается одно — ряд «кто и где» в подвале
                    // рейки, — а триггер у него свой, не эта кнопка, и шва с
                    // ней не возникает. Появится кнопка с меню вверх — вырез
                    // переедет вниз тем же приёмом.
                    .when(side == Side::Up, |this| this.border_b_1())
                    // Скругление крупного органа — `lg` из файла темы (8),
                    // как у карточки и панели: меню с ними одного роста.
                    //
                    // А угол СО СТОРОНЫ ИСТОЧНИКА срезан: меню не висит рядом
                    // с кнопкой, а растёт из неё — тот же приём, которым
                    // панель уходит правым краем заподлицо с окном. Скруглить
                    // этот угол значило бы оторвать меню от того, что его
                    // позвало, и оно стало бы просто прямоугольником рядом.
                    .rounded(t.radius_lg)
                    // Срезан тот угол, которым меню примыкает к кнопке: он
                    // зависит и от стороны по вертикали, и от края по
                    // горизонтали.
                    .map(|this| match (side, edge) {
                        (Side::Down, Edge::Left) => this.rounded_tl(px(0.)),
                        (Side::Down, Edge::Right) => this.rounded_tr(px(0.)),
                        (Side::Up, Edge::Left) => this.rounded_bl(px(0.)),
                        (Side::Up, Edge::Right) => this.rounded_br(px(0.)),
                    })
                    // Поля — ВНУТРИ, отдельной коробкой. Отрезок верхнего
                    // контура обязан идти от края до края, а при полях на
                    // самой поверхности он оказывался вдвинут на пять точек с
                    // каждой стороны и до кнопки не доставал.
                    .child(v_flex().w_full().p(px(5.)).gap(px(1.)).children(
                    items.iter().enumerate().map(|(i, item)| match item {
                        Item::Line => div()
                            .my(px(4.))
                            .mx(px(6.))
                            .h(px(1.))
                            .bg(line.opacity(0.6))
                            .into_any_element(),
                        Item::Act {
                            label,
                            note,
                            danger,
                            current,
                            on_click,
                        } => {
                            let on_click = on_click.clone();
                            div()
                                .id(("item", i))
                                .w_full()
                                .px(px(10.))
                                .py(px(7.))
                                // Скругление мелкого органа — `sm` из файла
                                // темы (4). Стояло `px(6.)` — четвёртое
                                // значение в ящике, где власть обещает два.
                                .rounded(t.radius)
                                // Кегль как у вкладок, а не из нашей шкалы:
                                // меню стоит вплотную к полосе вкладок и
                                // читается с ними одной семьёй. Вкладка берёт
                                // размер у набора (`text_sm`), и мы берём тот
                                // же — близкое, но своё число читалось бы
                                // рассогласованием.
                                .text_sm()
                                .cursor_pointer()
                                .tab_index(0)
                                .when(*danger, |this| this.text_color(t.danger))
                                .hover(|s| {
                                    if *danger {
                                        s.bg(t.danger.opacity(0.07))
                                    } else {
                                        s.bg(t.accent)
                                    }
                                })
                                .focus_visible(|s| {
                                    if *danger {
                                        s.bg(t.danger.opacity(0.07))
                                    } else {
                                        s.bg(t.accent)
                                    }
                                })
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(
                                    v_flex()
                                        .flex_1()
                                        .gap(px(1.))
                                        // Имя пункта весом, а не только
                                        // цветом: подпись под ним того же
                                        // роста, и одного оттенка мало —
                                        // строки сливаются в один блок, и
                                        // непонятно, где имя раздела, а где
                                        // рассказ о нём. Вес тот же, каким
                                        // чип отличает имя от подписи.
                                        .child(
                                            div()
                                                .when(note.is_some(), |this| {
                                                    this.font_weight(crate::theme::weight::NAME)
                                                })
                                                .child(label.clone()),
                                        )
                                        .when_some(note.clone(), |this, note| {
                                            this.child(
                                                div()
                                                    .text_size(crate::theme::size::LABEL)
                                                    .text_color(crate::theme::caption(cx))
                                                    .child(note),
                                            )
                                        }),
                                )
                                // Галочка у нынешнего выбора — та же, что у
                                // отметки чипа: один знак на всё окно.
                                .when(*current, |this| {
                                    this.child(
                                        gpui_component::Icon::empty()
                                            .path("icons/check.svg")
                                            .size(crate::theme::size::MARK)
                                            .text_color(t.success),
                                    )
                                })
                                // Нажали — закрываем и делаем. Меню, которое
                                // осталось открытым после действия, заставляет
                                // гадать, случилось ли оно.
                                //
                                // **Дело откладывается на следующий кадр, и
                                // другого пункта меню не бывает.** Пункт
                                // исполняется, пока список ещё закрывается, и
                                // всё, что поднимает в этот миг вопрос,
                                // получает ответ «да» от ТОГО ЖЕ щелчка,
                                // которым пункт выбрали. Поймано живым
                                // прогоном окна 1c-connect на удалении
                                // карточки: вопрос не появлялся ни разу, а
                                // карточка исчезала. Рядом нашлись ещё два
                                // таких же, и один страшнее — «Загрузить в
                                // 1С» перезаписывает конфигурацию базы, а
                                // спрашивать об этом как раз переставала.
                                //
                                // Окно лечило это у себя, своим
                                // конструктором пунктов. Урок переезжает в
                                // ящик целиком: зовущий не должен помнить о
                                // нём — пункт, который умеет сработать
                                // слишком рано, здесь просто невыразим.
                                .on_click(cx.listener(move |state, _, window, cx| {
                                    state.dismiss(window, cx);
                                    let on_click = on_click.clone();
                                    window.defer(cx, move |window, cx| on_click(window, cx));
                                }))
                                .into_any_element()
                        }
                    }),
                    ))
            })
            .into_any_element()
    }
}
