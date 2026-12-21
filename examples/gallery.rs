//! Галерея органов: каждый элемент чертежа в деле, прежде чем собирать разделы.
//!
//! ```text
//! cargo run -p okta-ui --example gallery
//! ```
//!
//! Зачем отдельно от `shell.rs`: тот считает кадры и проверяет раскладку, а
//! этот показывает органы. У каждого примера одна работа.
//!
//! Экраны переключаются рейкой — заодно проверяется её выбранное состояние.
//!
//! **Органы здесь настоящие.** Поля печатают, список открывается,
//! переключатель переключает, панель открывается и закрывается. Нарисованная
//! похожесть утверждала бы вид, которого у настоящих органов нет: у поля своя
//! высота, рамка фокуса, каретка и состояние ошибки.

use gpui::{
    actions, div, prelude::FluentBuilder, px, size, App, AppContext, Context, Entity,
    Focusable, InteractiveElement, IntoElement, KeyBinding, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, WindowOptions,
};
use gpui_component::{
    collapsible::Collapsible,
    h_flex,
    input::{Input, InputState},
    select::{Select, SelectState},
    sidebar::{Sidebar, SidebarGroup, SidebarMenu, SidebarMenuItem},
    tab::TabBar,
    v_flex, ActiveTheme, Icon, IndexPath, Root, ThemeMode, TitleBar,
};
use okta_ui::{theme, Block, Button, Chip, IconButton, Mark, Row, Rows, Shell};

/// Путь файла учётных данных в образце формы: в окне он с рабочего места,
/// значит виндовый.
const CRED: &str = r"C:\srv\proekty.cred";

actions!(gallery, [ClosePanel, FocusNext, FocusPrev, ToggleHalf]);

/// Меняет половину вида на обратную — одно решение на кнопку в шапке и на
/// привязку клавиши (`Ctrl+Alt+D`), а не два отдельных, которые могут
/// разойтись.
fn toggle_half(cx: &mut App) {
    let next = if cx.theme().is_dark() {
        ThemeMode::Light
    } else {
        ThemeMode::Dark
    };
    theme::mode(next, cx);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Lists,
    Progress,
    Forms,
    Tree,
    Entry,
    Panel,
}

impl Screen {
    fn all() -> [(Screen, &'static str, &'static str); 6] {
        [
            (Screen::Lists, "Перечни", "icons/list.svg"),
            (Screen::Progress, "Ход работы", "icons/activity.svg"),
            (Screen::Forms, "Формы", "icons/square-pen.svg"),
            (Screen::Tree, "Дерево и доступ", "icons/folder-tree.svg"),
            (Screen::Entry, "Вход", "icons/log-in.svg"),
            (Screen::Panel, "Панель", "icons/panel-right.svg"),
        ]
    }

    fn title(self) -> &'static str {
        Screen::all()
            .into_iter()
            .find(|(s, _, _)| *s == self)
            .map(|(_, t, _)| t)
            .unwrap_or("")
    }
}

struct Gallery {
    rail: Entity<Rail>,
    work: Entity<Work>,
    head: Entity<Head>,
    chrome: Entity<Chrome>,
    panel: Entity<Side>,
    /// Открыта ли панель. Отдельной сущностью от [`Current`] нарочно: раскладку
    /// меняет только она, и смена экрана не должна перерисовывать строй.
    open: Entity<PanelOpen>,
    /// Развёрнута ли рейка — тоже ширина, тоже раскладка.
    rail_open: Entity<RailOpen>,
    /// Фокус корня. Без него привязки клавиш не работают вовсе: пока в окне
    /// не сфокусировано ничего, контекст `Gallery` не включён, и Tab с Esc
    /// уходят в никуда. Берём фокус на себя в первом кадре.
    focus: gpui::FocusHandle,
    focused_once: bool,
}

/// Какой экран открыт и как сюда пришли.
///
/// Отдельной сущностью: её читают и рейка, и середина, и стрелки в полосе
/// заголовка. Ход хранится здесь, а не в полосе: шаг делает рейка, а помнить
/// его должен тот, кто знает, где мы.
struct Current {
    now: Screen,
    past: Vec<Screen>,
    future: Vec<Screen>,
}

impl Current {
    fn new(now: Screen) -> Self {
        Self {
            now,
            past: Vec::new(),
            future: Vec::new(),
        }
    }

    /// Перейти. Шаг вперёд обрывает ветку, в которую уже не вернуться.
    fn go(&mut self, screen: Screen) {
        if screen == self.now {
            return;
        }
        self.past.push(self.now);
        self.future.clear();
        self.now = screen;
    }

    fn back(&mut self) {
        if let Some(prev) = self.past.pop() {
            self.future.push(self.now);
            self.now = prev;
        }
    }

    fn forward(&mut self) {
        if let Some(next) = self.future.pop() {
            self.past.push(self.now);
            self.now = next;
        }
    }
}

struct PanelOpen(bool);

/// Развёрнута ли рейка. Своей сущностью: ширину столбца читает строй, а
/// подписи рисует сама рейка, и оба должны видеть одно и то же.
struct RailOpen(bool);

/// Свёрнута ли рейка сейчас: по выбору человека или потому, что окно узкое.
///
/// Правило о ширине одно на двоих — [`okta_ui::rail_fits`]. Узкому окну рейка
/// сворачивается сама: иначе от работы остаётся полоса, а объявленный
/// наименьший размер окна становится обещанием, которого строй не держит.
fn rail_collapsed(open: bool, window: &Window) -> bool {
    let viewport: f32 = window.viewport_size().width.into();
    !open || !okta_ui::rail_fits(viewport, okta_ui::RAIL)
}

struct Rail {
    current: Entity<Current>,
    open: Entity<RailOpen>,
}

impl Render for Rail {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = self.current.read(cx).now;
        let collapsed = rail_collapsed(self.open.read(cx).0, window);
        let open = self.open.clone();
        // Своя шапка, а не `Sidebar::header`: тот отбивает её сверху на 12
        // (на 8 у свёрнутой), и кнопка вставала ниже стрелок хода. Ряд
        // ростом ровно с полосу заголовка держит их на одной линии.
        v_flex()
            .size_full()
            // Подложка рейки идёт от самого верха: полоса заголовка
            // начинается правее неё, и шапка рейки — часть рейки, а не
            // продолжение полосы.
            .bg(cx.theme().sidebar)
            .child(
                h_flex()
                    .w_full()
                    .h(theme::height::TITLE_BAR)
                    // Одно поле от края на всё окно — `theme::space::EDGE`.
                    .px(theme::space::EDGE)
                    .items_center()
                    .child(
                        IconButton::bare("rail-toggle", "icons/panel-left.svg").on_click(
                            move |_, _, cx| {
                                open.update(cx, |o, cx| {
                                    o.0 = !o.0;
                                    cx.notify();
                                });
                            },
                        ),
                    ),
            )
            .child(div().flex_1().min_h_0().child(
        Sidebar::new("rail")
            .collapsible(true)
            .collapsed(collapsed)
            // Внизу рейки — «кто и где»: по нему переключают площадку, и он
            // же отвечает на вопрос «куда я сейчас смотрю». Список площадок —
            // то же меню, что по трём точкам, только с отметкой выбранного и
            // всплывает вверх: вниз ему некуда.
            .footer(
                div().w_full().child(
                    okta_ui::Menu::new("sites")
                        .up()
                        .width(px(236.))
                        .trigger(
                            okta_ui::Who::new("who", "backend.srv.example.test")
                                .note("срез на 14:32")
                                .icon("icons/server.svg"),
                        )
                        // Состав по чертежу (`mock-rail.html`, `.sites`):
                        // площадки, черта, подробности и добавление. Отключения
                        // в самом переключателе нет нарочно — рука уже в
                        // движении, и разрушительное действие тут не место;
                        // оно живёт в подробностях площадки.
                        .choice("backend.srv.example.test", true, |_, _| {})
                        .choice("stand-07.example.test", false, |_, _| {})
                        .choice("build-02.example.test", false, |_, _| {})
                        .line()
                        .item("Подробности площадки", |_, _| {})
                        .item("Добавить площадку…", |_, _| {}),
                ),
            )
            .child(
                SidebarGroup::new("Органы").child(SidebarMenu::new().children(
                    Screen::all().map(|(screen, name, icon)| {
                        let current = self.current.clone();
                        SidebarMenuItem::new(name)
                            .icon(Icon::empty().path(icon))
                            .label_style(
                                gpui::StyleRefinement::default().text_size(theme::size::TITLE),
                            )
                            .active(screen == now)
                            .on_click(move |_, _, cx| {
                                current.update(cx, |c, cx| {
                                    c.go(screen);
                                    cx.notify();
                                });
                            })
                    }),
                )),
            ),
            ))
    }
}

struct Head {
    current: Entity<Current>,
}

impl Render for Head {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .w_full()
            .py_4()
            .justify_between()
            .items_center()
            .child(
                div()
                    .text_size(theme::size::SECTION)
                    .font_weight(theme::weight::HEADING)
                    .child(self.current.read(cx).now.title()),
            )
            .child(IconButton::bare("refresh", "icons/refresh-cw.svg"))
    }
}

struct Chrome {
    current: Entity<Current>,
}

impl Render for Chrome {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (can_back, can_forward) = {
            let c = self.current.read(cx);
            (!c.past.is_empty(), !c.future.is_empty())
        };
        let back = self.current.clone();
        let forward = self.current.clone();

        TitleBar::new()
            .h(theme::height::TITLE_BAR)
            // Кнопки окна у набора прижаты к краю; отводим им то же поле,
            // что и знакам слева, с поправкой на их коробку.
            .pr(theme::space::EDGE_WINDOW_CONTROLS)
            .child(
            h_flex()
                .gap(px(2.))
                .items_center()
                // Слева от стрелок — место под выбор админки, когда их станет
                // несколько. Пока пусто: подпись здесь повторяла бы заголовок
                // раздела, который и так виден ниже.
                .child(
                    IconButton::bare("nav-back", "icons/arrow-left.svg")
                        .enabled(can_back)
                        .on_click(move |_, _, cx| {
                            back.update(cx, |c, cx| {
                                c.back();
                                cx.notify();
                            });
                        }),
                )
                .child(
                    IconButton::bare("nav-forward", "icons/arrow-right.svg")
                        .enabled(can_forward)
                        .on_click(move |_, _, cx| {
                            forward.update(cx, |c, cx| {
                                c.forward();
                                cx.notify();
                            });
                        }),
                )
                // Переключатель половины: виден всегда, в самой заметной
                // полосе окна — владельцу незачем искать его по разделам.
                // Значок называет ДЕЙСТВУЮЩУЮ половину (солнце — светлая,
                // луна — тёмная), а не ту, в которую щелчок уводит: так
                // видно состояние, не гадая по значку.
                .child(
                    IconButton::bare(
                        "toggle-half",
                        if cx.theme().is_dark() {
                            "icons/moon.svg"
                        } else {
                            "icons/sun.svg"
                        },
                    )
                    .on_click(|_, _, cx| toggle_half(cx)),
                ),
        )
    }
}

/// Правая панель: показывает строй панели и закрывается по-настоящему.
struct Side {
    open: Entity<PanelOpen>,
}

impl Render for Side {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let shut = {
            let open = self.open.clone();
            move |cx: &mut App| {
                open.update(cx, |o, cx| {
                    o.0 = false;
                    cx.notify();
                });
            }
        };
        let on_close = shut.clone();
        let on_back = shut;

        okta_ui::Panel::new("Запуск шлюза")
            .crumb("служба хоста · srvd.service")
            .menu(
                okta_ui::Menu::new("panel-menu")
                    .item("Опросить сейчас", |_, _| {})
                    .item("Открыть журнал службы", |_, _| {})
                    .line()
                    .danger("Удалить сервер", |_, _| {}),
            )
            .on_close(move |_, _, cx| on_close(cx))
            .on_back(move |_, _, cx| on_back(cx))
            .action(Button::new("run", "Запустить").primary().foot())
            .child(
                v_flex()
                    .gap_3()
                    .child(label("Что произошло", cx))
                    .child(div().text_size(theme::size::NOTE).child(
                        "Машина перезагружена в 03:40. Служба не запустилась, и запускать \
                         её после загрузки некому: задача сторожа не заведена.",
                    ))
                    .child(label("Из чего поднята", cx))
                    .child(
                        Rows::new()
                            .row(Row::new("Размещение").value("служба хоста"))
                            .row(Row::new("Юнит").value("srvd.service"))
                            .row(Row::new("Слушает").value("8443")),
                    ),
            )
    }
}

/// Подпись над куском: что именно он показывает.
fn label(text: &str, cx: &App) -> impl IntoElement {
    div()
        .pt_4()
        .pb_1()
        .text_size(theme::size::LABEL)
        .text_color(cx.theme().muted_foreground)
        .child(text.to_string())
}

/// Поле ввода: настоящее, с подчёркиванием в фокусе.
///
/// Рамка-свечение у набора в этом окне чужая: она загорается и тянет взгляд.
/// Подчёркивание говорит «каретка здесь» и молчит в остальное время.
fn field(state: &Entity<InputState>, mono: bool, window: &Window, cx: &App) -> impl IntoElement {
    let focused = state.read(cx).focus_handle(cx).is_focused(window);
    div()
        .when(mono, |this| this.font_family(theme::MONO))
        .border_b_2()
        .border_color(if focused {
            cx.theme().ring
        } else {
            gpui::transparent_white()
        })
        .child(Input::new(state).focus_bordered(false))
}

/// Подпись поля внутри листа: без отбивки сверху — её даёт сам лист.
fn label_plain(text: &str, cx: &App) -> impl IntoElement {
    div()
        .text_size(theme::size::LABEL)
        .text_color(cx.theme().muted_foreground)
        .child(text.to_string())
}

/// Знак состояния в своей коробке — тот же, что отметка чипа.
///
/// Цветных кружков в окне нет: состояние говорит знаком и словом, цвет только
/// оттенок знака. Иначе «сломано» на одном экране сказано дважды.
fn state_mark(mark: Mark, word: &str, cx: &App) -> impl IntoElement {
    let color = match mark {
        Mark::Ok => cx.theme().success,
        Mark::Warn => cx.theme().warning,
        Mark::Bad => cx.theme().danger,
        Mark::Busy => cx.theme().info,
        _ => cx.theme().muted_foreground,
    };
    h_flex()
        .gap(px(11.))
        .items_center()
        .child(
            div()
                .flex_shrink_0()
                .size(theme::height::GLYPH)
                .flex()
                .items_center()
                .justify_center()
                .text_color(color)
                .text_size(theme::size::MARK)
                .map(|this| match mark {
                    Mark::Ok => this.child(Icon::empty().path("icons/check.svg").size(theme::size::MARK)),
                    Mark::Warn | Mark::Bad => this.child("!"),
                    Mark::Busy => this.child("…"),
                    Mark::Off => this.child("–"),
                    Mark::None => this,
                }),
        )
        .child(div().text_size(theme::size::TITLE).child(word.to_string()))
}

struct Work {
    current: Entity<Current>,
    open: Entity<PanelOpen>,
    /// Раскрыто ли «Дополнительно». Открытость держит вызывающий: органы
    /// набора управляемые, своего состояния у них нет.
    more_open: bool,
    /// Какая доля переключателя выбрана.
    rod: usize,
    /// Раскрыт ли узел дерева. Держит вызывающий — орган своего не помнит.
    srv_open: bool,
    find: Entity<InputState>,
    host: Entity<InputState>,
    user: Entity<InputState>,
    cred: Entity<InputState>,
    mount: Entity<InputState>,
    smb: Entity<InputState>,
    encoding: Entity<InputState>,
    scope: Entity<SelectState<Vec<gpui::SharedString>>>,
}

impl Render for Work {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match self.current.read(cx).now {
            Screen::Lists => lists(cx).into_any_element(),
            Screen::Progress => progress(cx).into_any_element(),
            Screen::Forms => self.forms(window, cx).into_any_element(),
            Screen::Tree => self.tree_screen(cx).into_any_element(),
            Screen::Entry => self.entry_screen(window, cx).into_any_element(),
            Screen::Panel => self.panel_screen(cx).into_any_element(),
        }
    }
}

/// Экран «Перечни»: чип во всех состояниях, группа, плотные строки.
fn lists(cx: &App) -> impl IntoElement {
    v_flex()
        .pb(px(24.))
        .child(label("Чип: отметки", cx))
        .child(
            Block::bare()
                .child(Chip::new("c1", "Сделано").mark(Mark::Ok).note("шлюз на хосте · 5 контейнеров").chevron(true).on_click(|_, _, _| {}))
                .child(Chip::new("c2", "Разошлось").mark(Mark::Warn).note("было srv-01, стало srv.example.test").chevron(true).on_click(|_, _, _| {}))
                .child(Chip::new("c3", "Сломано").mark(Mark::Bad).note("не отвечает на 8443").chevron(true).on_click(|_, _, _| {}))
                .child(Chip::new("c4", "Идёт работа").mark(Mark::Busy).note("загружено 3 образа из 5").chevron(true).on_click(|_, _, _| {}))
                .child(Chip::new("c5", "Неприменимо").mark(Mark::Off).note("только для машины с Linux").chevron(true).on_click(|_, _, _| {})),
        )
        .child(label("Чип: без отметки, без стрелки, выбранный", cx))
        .child(
            Block::bare()
                .child(Chip::new("c6", "Запись без отметки").note("перечисление, а не приговор").chevron(true).on_click(|_, _, _| {}))
                .child(Chip::new("c7", "Без стрелки").mark(Mark::Ok).note("панели у этой записи нет"))
                .child(Chip::new("c8", "Выбранный").mark(Mark::Ok).note("его панель открыта справа").chevron(true).on_click(|_, _, _| {}).current(true)),
        )
        .child(label("Плотные строки: их читают, а не нажимают", cx))
        .child(
            Rows::new()
                .row(Row::new("Ядро").value("6.18.38-astra"))
                .row(Row::new("Свободно").value("57 ГБ"))
                .row(Row::new("Права администратора").value("есть"))
                .row(Row::new("Комплект").value("C:\\dev\\example-app\\target\\debug").wrap(true)),
        )
        .child(label("Состояние: знак и слово", cx))
        .child(
            v_flex()
                .gap_2()
                .child(state_mark(Mark::Ok, "Работает", cx))
                .child(state_mark(Mark::Bad, "Не работает", cx))
                .child(state_mark(Mark::Off, "Не проверялось", cx)),
        )
}

/// Экран «Ход работы»: шаги обряда, полосы, журнал, тревога и замечание.
fn progress(cx: &App) -> impl IntoElement {
    let t = cx.theme();
    // Кружков с заливкой нет: цветовые пятна не в строе этого окна. Номер шага
    // стоит у всех трёх — иначе у сделанного он пропадал, и глаз искал первый.
    // Идущий отличает не цвет, а ещё и линейка слева: по одной насыщенности
    // его было не отличить от будущего, а это главное, что ищут на экране.
    let step = |n: &str, title: &str, note: &str, done: bool, now: bool| {
        // Две коробки, а не одна: `border_color` красит все стороны разом, и
        // линейка идущего шага покрасила бы заодно волосяную линию снизу -
        // через всю строку, чёрным. Снаружи линейка, внутри разделитель.
        div()
            .w_full()
            // Линейка стоит у всех, у чужих прозрачная: иначе идущий шаг
            // сдвигался бы на два пикселя.
            .border_l_2()
            .border_color(if now { t.foreground } else { gpui::transparent_white() })
            .child(
        h_flex()
            .w_full()
            .gap(px(13.))
            .py(px(13.))
            .pl(px(9.))
            // Номер по центру обеих строк: по верхней он висит и тянет
            // взгляд вверх, мимо подписи, ради которой шаг и читают.
            .items_center()
            .border_b_1()
            .border_color(t.border.opacity(0.6))
            .child(
                div()
                    .flex_shrink_0()
                    .size(px(22.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .font_family("JetBrains Mono")
                    .text_size(theme::size::MARK)
                    .map(|this| {
                        if done {
                            this.text_color(t.success)
                        } else if now {
                            this.text_color(t.foreground)
                                .font_weight(theme::weight::NAME)
                        } else {
                            this.text_color(t.muted_foreground)
                        }
                    })
                    .child(n.to_string()),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(theme::size::TITLE)
                            .font_weight(theme::weight::NAME)
                            .when(done, |this| this.text_color(t.muted_foreground))
                            .child(title.to_string()),
                    )
                    .child(
                        div()
                            .text_size(theme::size::NOTE)
                            .text_color(t.muted_foreground)
                            .child(note.to_string()),
                    ),
            ),
            )
    };
    // Полоса с числом: без числа видно долю, но не видно, доля чего.
    let bar = |share: f32, count: &str| {
        h_flex()
            .w_full()
            .gap_3()
            .items_center()
            .child(
                div()
                    .flex_1()
                    // Тоньше чертёжных шести: сплошная заливка в шесть пикселей
                    // читается грубо и перебивает собой строки вокруг.
                    .h(px(4.))
                    .rounded(px(2.))
                    // Подложка линией, а не приглушённым: `muted` на бумаге
                    // даёт 1,19:1, и пустой доли попросту не видно.
                    .bg(t.border)
                    .overflow_hidden()
                    .child(
                        div()
                            .h_full()
                            .w(gpui::relative(share))
                            .rounded(px(2.))
                            .bg(t.foreground.opacity(0.7)),
                    ),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .font_family("JetBrains Mono")
                    .text_size(theme::size::NOTE)
                    .text_color(t.muted_foreground)
                    .child(count.to_string()),
            )
    };
    let log_line = |time: &str, mark: &str, text: &str, color| {
        h_flex()
            .w_full()
            .gap_3()
            .py(px(2.))
            .border_b_1()
            .border_color(t.border.opacity(0.4))
            .font_family("JetBrains Mono")
            .text_size(theme::size::NOTE)
            .child(
                div()
                    .w(px(62.))
                    .flex_shrink_0()
                    .text_color(t.muted_foreground)
                    .child(time.to_string()),
            )
            .child(
                div()
                    .w(px(14.))
                    .flex_shrink_0()
                    .text_color(color)
                    .child(mark.to_string()),
            )
            .child(div().flex_1().min_w_0().child(text.to_string()))
    };
    // Замечание и тревога стоят на одной вертикали: поля у них одни, а разница
    // в подложке. Разъехавшись, два «!» читались как разные знаки.
    let notice = |color, text: &str, loud: bool| {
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
                    .font_family("JetBrains Mono")
                    .child("!"),
            )
            .child(
                // `min_w_0` обязателен: без него строка не переносится, а
                // уезжает под край колонки и молча обрезается.
                div()
                    .flex_1()
                    .min_w_0()
                    .text_size(theme::size::NOTE)
                    .when(!loud, |this| this.text_color(t.muted_foreground))
                    .child(text.to_string()),
            )
    };

    v_flex()
        .pb(px(24.))
        .child(label("Шаги обряда: сделано, идёт, впереди", cx))
        .child(
            v_flex()
                .child(step("1", "Паспорт машины", "ядро 6.18.38 · 57 ГБ свободно", true, false))
                .child(step("2", "Загрузка образов", "3 из 5 · backend-img", false, true))
                .child(step("3", "Корень удостоверяющего центра", "ждёт", false, false)),
        )
        .child(label("Полоса хода: доля сделанного", cx))
        .child(
            v_flex()
                .gap_3()
                .child(bar(0.6, "3 из 5"))
                .child(bar(1.0, "5 из 5")),
        )
        .child(label("Журнал: время, отметка, строка", cx))
        .child(
            v_flex()
                .child(log_line("16:51:01", "·", "паспорт машины снят", t.muted_foreground))
                .child(log_line("16:51:04", "+", "образы загружены", t.success))
                .child(log_line("16:51:09", "!", "комплект не выбран", t.danger)),
        )
        .child(label("Замечание и тревога", cx))
        .child(
            v_flex()
                .gap_2()
                .child(notice(
                    t.warning,
                    "Имя папки занято. Подпись взята по родительской папке; внутри службы она должна быть своя.",
                    false,
                ))
                .child(notice(
                    t.danger,
                    "Права сотрудника на документ не проверяются. Спросивший получит ответ из любого документа этой службы.",
                    true,
                )),
        )
}

impl Work {
    /// Экран «Формы»: поля, выбор, переключатель рода, свёрнутое, файл.
    fn forms(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = cx.theme();
        let open = self.more_open;
        let rod = self.rod;

        v_flex()
            .pb(px(24.))
            .child(label("Поле с кнопкой выбора — путь рабочего места", cx))
            .child(
                h_flex()
                    .w_full()
                    .gap(px(7.))
                    .child(div().flex_1().child(field(&self.cred, true, window, cx)))
                    .child(Button::new("pick", "Выбрать…")),
            )
            .child(label("Поле без кнопки — путь на машине", cx))
            .child(field(&self.mount, true, window, cx))
            .child(label("Переключатель рода", cx))
            .child(
                // Орган набора, а не две крашеные коробки: он переключается,
                // ходит стрелками и знает своё выбранное состояние. Ширину
                // держит по содержимому — растянутый во всю колонку, он
                // оставлял пустой хвост подложки.
                div().flex().child(
                    TabBar::new("rod")
                        .segmented()
                        .selected_index(rod)
                        .on_click(cx.listener(|this, i: &usize, _, cx| {
                            this.rod = *i;
                            cx.notify();
                        }))
                        .child("Билет Kerberos")
                        .child("Пароль"),
                ),
            )
            .child(label("Выбор из списка", cx))
            .child(Select::new(&self.scope))
            .child(label("Файл: путь, который показывают, а не правят", cx))
            .child(
                h_flex()
                    .w_full()
                    .gap(px(10.))
                    .items_center()
                    .p(px(9.))
                    // То же скругление, что у поля рядом: два разных у соседних
                    // коробок читаются как две разные вещи.
                    .rounded(t.radius)
                    .border_1()
                    .border_color(t.border)
                    .bg(t.popover)
                    .child(Icon::empty().path("icons/file.svg").size(px(15.)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .font_family("JetBrains Mono")
                            .text_size(theme::size::NOTE)
                            .child("mount error(112): Host is down"),
                    ),
            )
            .child(label("Дополнительно: раскрывается по-настоящему", cx))
            .child(
                Collapsible::new()
                    .open(open)
                    .motion_id("more")
                    // Открывашка своя, по чертежу: строка со стрелкой, без
                    // карточки и без подложки. Движение — органа набора.
                    .child(
                        h_flex()
                            .id("more-toggle")
                            .w_full()
                            .py_2()
                            .gap_2()
                            .items_center()
                            .cursor_pointer()
                            .tab_index(0)
                            .border_t_1()
                            .border_color(t.border.opacity(0.6))
                            .text_color(t.muted_foreground)
                            .hover(|s| s.text_color(t.foreground))
                            .focus(|s| s.text_color(t.foreground))
                            .child(
                                Icon::empty()
                                    .path(if open {
                                        "icons/chevron-down.svg"
                                    } else {
                                        "icons/chevron-right.svg"
                                    })
                                    .size(px(14.)),
                            )
                            .child(div().text_size(theme::size::NOTE).child("Дополнительно"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.more_open = !this.more_open;
                                cx.notify();
                            })),
                    )
                    .content(
                        // `w_full` обязателен: содержимое открывашки само по
                        // себе шириной с текст, и поля внутри сжимались, хотя
                        // такие же поля выше идут во всю колонку.
                        v_flex()
                            .w_full()
                            .gap_2()
                            .pb_2()
                            .child(label("Версия SMB", cx))
                            .child(field(&self.smb, false, window, cx))
                            .child(label("Кодировка имён", cx))
                            .child(field(&self.encoding, false, window, cx)),
                    ),
            )
    }

    /// Экран «Дерево и доступ»: узел с листьями и цепочка доступа.
    fn tree_screen(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let open = self.srv_open;
        v_flex()
            .pb(px(24.))
            .child(label("Дерево: узел раскрывается, лист открывает панель", cx))
            .child(
                v_flex()
                    .child(
                        okta_ui::Srv::new("srv-otk", "Документы ОТК")
                            .note("sample-docs-otk · 1234 · 12 корпусов")
                            .open(open)
                            .on_toggle(cx.listener(|this, _, _, cx| {
                                this.srv_open = !this.srv_open;
                                cx.notify();
                            }))
                            .child(
                                okta_ui::Leaf::new("l1", "Договоры")
                                    .note(r"\\server1\otk\dogovory")
                                    .value("4 812")
                                    .current(true),
                            )
                            .child(
                                okta_ui::Leaf::new("l2", "Акты")
                                    .note(r"\\server1\otk\akty")
                                    .value("2 140"),
                            )
                            .child(
                                okta_ui::Leaf::new("l3", "Чертежи")
                                    .note(r"D:\ОТК\Чертежи")
                                    .value("5 456"),
                            ),
                    )
                    .child(
                        okta_ui::Srv::new("srv-buh", "Бухгалтерия")
                            .note("sample-docs-buh · 1235 · 3 корпуса")
                            .on_toggle(|_, _, _| {}),
                    ),
            )
            .child(label("Цепочка доступа: кто это увидит", cx))
            .child(
                okta_ui::Flow::new()
                    .link("Папка на файловом сервере", Some(r"\\server3\proekty"), true)
                    .step(
                        "↓",
                        "Служба читает её под учётной записью idx-svc@EXAMPLE.TEST. Что доступно этой записи, то и попадёт в поиск: запись с доступом ко всем папкам сервера отдаст в поиск всё.",
                    )
                    .link(
                        "Службы поиска ещё нет",
                        Some("папка добавляется без корпуса"),
                        false,
                    ),
            )
    }

    /// Экран «Вход»: лист по центру, поиск и ключ.
    fn entry_screen(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .pb(px(24.))
            .child(label("Поиск: сужает то, что уже на экране", cx))
            .child(okta_ui::Find::new(&self.find))
            .child(label("Ключ: его сверяют посимвольно", cx))
            .child(okta_ui::Key::new("Отпечаток корня", "3f:a1:9c:2e:77:0b"))
            .child(label("Лист входа: окно без рейки и без панели", cx))
            .child(
                div()
                    .w_full()
                    .h(px(420.))
                    .border_1()
                    .border_color(cx.theme().border.opacity(0.6))
                    .rounded(cx.theme().radius)
                    .flex()
                    .child(
                        okta_ui::Card::new("Подключение к машине")
                            .crumb("ssh на машину с установленным Вольтом")
                            .child(label_plain("Адрес", cx))
                            .child(field(&self.host, true, window, cx))
                            .child(label_plain("Учётная запись", cx))
                            .child(field(&self.user, false, window, cx))
                            // Второй вход, а не отказ: окно проходится
                            // целиком на образцах, без машины.
                            .second(Button::new("demo", "Посмотреть на образцах"))
                            .action(Button::new("connect", "Подключиться").primary()),
                    ),
            )
    }

    /// Экран «Панель»: открывает настоящую панель справа.
    fn panel_screen(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let open = self.open.read(cx).0;
        v_flex()
            .pt_4()
            .gap_3()
            .items_start()
            .child(
                div()
                    .text_size(theme::size::KV)
                    .text_color(cx.theme().muted_foreground)
                    .child(if open {
                        "Панель справа. Закрывается крестиком, стрелкой возврата или Esc."
                    } else {
                        "Панель закрыта. На узком окне она ляжет поверх раздела, а не сожмёт его."
                    }),
            )
            .child(label("Меню по трём точкам: открывается, закрывается по щелчку мимо", cx))
            .child(
                okta_ui::Menu::new("work-menu")
                    .item("Опросить сейчас", |_, _| {})
                    .line()
                    .danger("Удалить сервер", |_, _| {}),
            )
            .child(
                Button::new("open-panel", if open { "Закрыть панель" } else { "Открыть панель" })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.open.update(cx, |o, cx| {
                            o.0 = !o.0;
                            cx.notify();
                        });
                    })),
            )
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let open = self.open.read(cx).0;
        if !self.focused_once {
            self.focused_once = true;
            window.focus(&self.focus, cx);
        }
        let rail_w = if rail_collapsed(self.rail_open.read(cx).0, window) {
            okta_ui::RAIL_MIN
        } else {
            okta_ui::RAIL
        };
        let shut = self.open.clone();

        div()
            .size_full()
            .track_focus(&self.focus)
            .key_context("Gallery")
            .on_action(move |_: &ClosePanel, _, cx| {
                shut.update(cx, |o, cx| {
                    o.0 = false;
                    cx.notify();
                });
            })
            .on_action(|_: &FocusNext, window: &mut Window, cx| window.focus_next(cx))
            .on_action(|_: &FocusPrev, window: &mut Window, cx| window.focus_prev(cx))
            .on_action(|_: &ToggleHalf, _, cx| toggle_half(cx))
            .child(
                Shell::new(self.work.clone())
                    .work_head(self.head.clone())
                    .rail(self.rail.clone())
                    .rail_width(rail_w)
                    .chrome(self.chrome.clone())
                    .when(open, |shell| shell.panel(self.panel.clone())),
            )
    }
}

fn main() {
    gpui_platform::application()
        .with_assets(gpui_kit_assets::AllAssets)
        .run(|cx: &mut App| {
            gpui_component::init(cx);
            if let Err(e) = okta_ui::theme::install(cx) {
                println!("{e}");
            }
            // Клавиатура: Esc закрывает панель, Tab обходит органы. Своих
            // привязок у набора на это нет, ставим сами.
            cx.bind_keys([
                KeyBinding::new("escape", ClosePanel, Some("Gallery")),
                KeyBinding::new("tab", FocusNext, Some("Gallery")),
                KeyBinding::new("shift-tab", FocusPrev, Some("Gallery")),
                // Светлая/тёмная половина — живой взгляд задачи 4. Сочетание
                // не занято остальными привязками этого окна.
                KeyBinding::new("ctrl-alt-d", ToggleHalf, Some("Gallery")),
            ]);

            let options = WindowOptions {
                window_bounds: Some(gpui::WindowBounds::Windowed(gpui::Bounds::centered(
                    None,
                    size(px(1200.), px(900.)),
                    cx,
                ))),
                window_min_size: Some(size(px(okta_ui::MIN_WINDOW), px(480.))),
                ..TitleBar::window_options()
            };

            cx.open_window(options, |window, cx| {
                let current = cx.new(|_| Current::new(Screen::Lists));
                let open = cx.new(|_| PanelOpen(false));
                let rail_open = cx.new(|_| RailOpen(true));
                let rail = cx.new(|_| Rail {
                    current: current.clone(),
                    open: rail_open.clone(),
                });
                let head = cx.new(|_| Head {
                    current: current.clone(),
                });
                let panel = cx.new(|_| Side { open: open.clone() });
                let work = cx.new(|cx| Work {
                    current: current.clone(),
                    open: open.clone(),
                    more_open: false,
                    rod: 0,
                    srv_open: true,
                    find: cx.new(|cx| {
                        InputState::new(window, cx).placeholder("Имя или путь")
                    }),
                    host: cx.new(|cx| {
                        InputState::new(window, cx).default_value("srv-01.example.test")
                    }),
                    user: cx.new(|cx| InputState::new(window, cx).default_value("administrator")),
                    cred: cx.new(|cx| InputState::new(window, cx).default_value(CRED)),
                    mount: cx.new(|cx| InputState::new(window, cx).default_value("/mnt/proekty")),
                    smb: cx.new(|cx| InputState::new(window, cx).default_value("3.1.1")),
                    encoding: cx.new(|cx| InputState::new(window, cx).default_value("utf8")),
                    scope: cx.new(|cx| {
                        SelectState::new(
                            vec![
                                gpui::SharedString::from("По файловым серверам"),
                                gpui::SharedString::from("По службам MCP"),
                                gpui::SharedString::from("По всей машине"),
                            ],
                            Some(IndexPath::new(0)),
                            window,
                            cx,
                        )
                    }),
                });
                let chrome = cx.new(|_| Chrome {
                    current: current.clone(),
                });

                let gallery = cx.new(|cx| Gallery {
                    focus: cx.focus_handle(),
                    focused_once: false,
                    rail,
                    work,
                    head,
                    chrome,
                    panel,
                    open,
                    rail_open,
                });
                cx.new(|cx| Root::new(gallery, window, cx))
            })
            .unwrap();
            cx.activate(true);
        });
}
