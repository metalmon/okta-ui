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
    actions, div, prelude::FluentBuilder, px, size, App, AppContext, Context, Entity, Focusable,
    InteractiveElement, IntoElement, KeyBinding, ParentElement, Render, SharedString,
    StatefulInteractiveElement, Styled, Window, WindowOptions,
};
use gpui_component::{
    collapsible::Collapsible,
    h_flex,
    input::InputState,
    tab::TabBar,
    v_flex, ActiveTheme, Icon, Root, ThemeMode, TitleBar, WindowExt,
};
use okta_ui::{
    theme, Block, Button, Chip, IconButton, LogLine, Mark, Notice, PanelMode, Row, Rows, Shell,
    Share, Sign, Stage, Step,
};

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
    Ask,
}

impl Screen {
    fn all() -> [(Screen, &'static str, &'static str); 7] {
        [
            (Screen::Lists, "Перечни", "icons/list.svg"),
            (Screen::Progress, "Ход работы", "icons/activity.svg"),
            (Screen::Forms, "Формы", "icons/square-pen.svg"),
            (Screen::Tree, "Дерево и доступ", "icons/folder-tree.svg"),
            (Screen::Entry, "Вход", "icons/log-in.svg"),
            (Screen::Panel, "Панель", "icons/panel-right.svg"),
            (Screen::Ask, "Вопрос", "icons/shield-question-mark.svg"),
        ]
    }

    /// Чем раздел занят — второй строкой в бутерброде. Нужна спрятанным: в
    /// них ходят редко, и одного имени мало.
    fn note(self) -> &'static str {
        match self {
            Screen::Lists => "чипы, отметки, плотные строки",
            Screen::Progress => "шаги, полоса хода, журнал",
            Screen::Forms => "поля, выбор, переключатели",
            Screen::Tree => "узлы, листья, цепочка доступа",
            Screen::Entry => "вход и поиск",
            Screen::Panel => "панель, диалоги, правка имени",
            Screen::Ask => "важный вопрос на всё окно",
        }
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
    foot: Entity<Foot>,
    chrome: Entity<Bar>,
    panel: Entity<Side>,
    /// Открыта ли панель. Отдельной сущностью от [`Current`] нарочно: раскладку
    /// меняет только она, и смена экрана не должна перерисовывать строй.
    open: Entity<PanelOpen>,
    /// Развёрнута ли рейка — тоже ширина, тоже раскладка.
    rail_open: Entity<RailOpen>,
    /// Режим «поверх»: рейка снята, панель висит всегда. См. [`OverMode`].
    over: Entity<OverMode>,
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

/// Идёт ли ЗАВЕДЕНИЕ нового предмета. Отдельной сущностью от [`PanelOpen`]:
/// «панель открыта» и «панель показывает форму заведения» — разные вопросы, и
/// сводить их в одно значило бы завести вторую меру одного факта.
struct PanelNew(bool);

/// Развёрнута ли рейка. Своей сущностью: ширину столбца читает строй, а
/// подписи рисует сама рейка, и оба должны видеть одно и то же.
struct RailOpen(bool);

/// Оболочка в режиме «поверх» (`PanelMode::Over`): рейки нет вовсе, разделы
/// переключаются вкладками в полосе заголовка — вторым способом навигации,
/// который держит `Shell`, а не только рейкой. Своей сущностью: это выбор
/// вида, а не состояние раздела, и трогает заодно и строй (`Shell::rail`,
/// `Shell::panel_mode`), и шапку (`Chrome`).
struct OverMode(bool);

/// Наложена ли сейчас накладка палитры (`PRIMARY_OVERLAY`) — держит
/// сущностью, чтобы кнопка в `Chrome` знала, что показать, и могла
/// переключить вид туда-обратно через `theme::install_with`, а не только
/// наложить его один раз на старте.
struct Overlay(bool);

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

        // Рейка — НАШ орган, а не чужой `Sidebar`: витрина обязана показывать
        // то, что ящик отдаёт наружу. Собрано так же, как зовёт её volt-window.
        let mut rail = okta_ui::Rail::new(collapsed).head(
            okta_ui::RailItem::new("rail-toggle", "icons/panel-left.svg", "Свернуть рейку")
                .on_click(move |_, _, cx| {
                    open.update(cx, |o, cx| {
                        o.0 = !o.0;
                        cx.notify();
                    });
                }),
        );

        rail = rail.group(
            "Органы",
            Screen::all()
                .iter()
                .map(|(screen, name, icon)| {
                    let screen = *screen;
                    let current = self.current.clone();
                    okta_ui::RailItem::new(*name, *icon, *name)
                        .active(screen == now)
                        .on_click(move |_, _, cx| {
                            current.update(cx, |c, cx| {
                                c.go(screen);
                                cx.notify();
                            });
                        })
                })
                .collect(),
        );

        // Внизу рейки — «кто и где»: по нему переключают площадку, и он же
        // отвечает на вопрос «куда я сейчас смотрю». Список площадок — то же
        // меню, что по трём точкам, только с отметкой выбранного и всплывает
        // вверх: вниз ему некуда.
        rail.foot(
            okta_ui::Menu::new("sites")
                .up()
                .width(px(236.))
                .trigger(
                    okta_ui::Who::new("who", "backend.srv.example.test")
                        .note("срез на 14:32")
                        // Свёрнутой рейке об этом надо СКАЗАТЬ: без этого `Who`
                        // рисует адрес и срез целиком в столбце шириной в
                        // значок, и они разваливаются по букве в строку.
                        .collapsed(collapsed)
                        .icon("icons/server.svg"),
                )
                .choice("backend.srv.example.test", true, |_, _| {})
                .choice("pilot-28.example.test", false, |_, _| {})
                .choice("home-gpu.example.test", false, |_, _| {})
                .line()
                .item("Подробности площадки", |_, _| {})
                .item("Добавить площадку…", |_, _| {}),
        )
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
            // Образец не держит мёртвых кнопок: у неё есть и имя, и дело.
            .child(
                IconButton::bare("refresh", "icons/refresh-cw.svg")
                    .tooltip("Перечитать")
                    .on_click(|_, _, cx| cx.refresh_windows()),
            )
    }
}

struct Bar {
    current: Entity<Current>,
    over: Entity<OverMode>,
    overlay: Entity<Overlay>,
    /// Своя полоса заголовка или стандартная (набора). Витрина держит обе
    /// рядом нарочно: разница видна только живьём — как окно тащится, какие
    /// кнопки справа и есть ли среди них разворот.
    standard: bool,
    /// Раскрыт ли поиск в полосе заголовка. Своё поле у самой полосы: кто
    /// ищет, тот и помнит — разделу под полосой это состояние не нужно.
    finding: bool,
    find: Entity<InputState>,
    /// Положен ли окну разворот. Переключается живьём: именно ради этого
    /// выключателя `Chrome` и заведён — у полосы набора его нет вовсе
    /// (`Window::window_controls` на Windows отвечает «можно всё»), и
    /// 1c-connect гасит разворот именно так.
    maximize: bool,
}

/// Итоговая подпись под разделом: чем сейчас можно управлять с клавиш.
///
/// Слот `Shell::work_foot` — единственное неподвижное место под перечнем, и
/// в приложении там стоит итог («28 записей, 3 не отвечают»). У витрины итог
/// другой: витрину проходят с клавиатуры, и напомнить об этом больше негде.
struct Foot;

impl Render for Foot {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .text_size(theme::size::NOTE)
            .text_color(theme::caption(cx))
            .child("Ctrl+Alt+D — сменить половину · Tab — по кнопкам · Esc — закрыть панель")
    }
}

impl Render for Bar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (can_back, can_forward) = {
            let c = self.current.read(cx);
            (!c.past.is_empty(), !c.future.is_empty())
        };
        let now = self.current.read(cx).now;
        let over = self.over.read(cx).0;
        let overlaid = self.overlay.read(cx).0;
        let back = self.current.clone();
        let forward = self.current.clone();
        let goto = self.current.clone();
        let toggle_over = self.over.clone();
        let toggle_overlay = self.overlay.clone();
        let finding = self.finding;
        let find_state = self.find.clone();
        let standard = self.standard;
        let me = cx.entity();

        // Полоса заголовка — орган ящика, а не набора: у набора кнопки
        // окна спрашивают платформу (`Window::window_controls`), и на
        // Windows разворот рисуется всегда, выключателя наружу нет.
        // Здесь он снят выбором — окно витрины выверено по ширине, и
        // растянутое на широкий экран оно рвёт строку.
        okta_ui::Chrome::new("window-chrome")
            .standard(self.standard)
            // Разворот — по выбору, и выбор этот живой: нажмите значок окна
            // справа и сверьте кнопки. У полосы НАБОРА он не гаснет никогда,
            // поэтому гасить его там орган запрещает паникой в отладке.
            .maximize(self.standard || self.maximize)
            .minimize(true)
            // Витрина держит все три кнопки и у своей полосы — чтобы разницу
            // с набором можно было сверить кнопка в кнопку, а не на словах.
            // Приложение, которому разворот не положен, гасит его
            // `maximize(false)` — и только у своей: просить об этом набор
            // значит получить панику в отладке (докстрока органа).
            .child(
            h_flex()
                .gap(px(2.))
                .items_center()
                // Слева от стрелок — место под выбор админки, когда их станет
                // несколько. Пока пусто: подпись здесь повторяла бы заголовок
                // раздела, который и так виден ниже.
                .child(
                    IconButton::bare("nav-back", "icons/arrow-left.svg")
                        .tooltip("Назад")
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
                        .tooltip("Вперёд")
                        .enabled(can_forward)
                        .on_click(move |_, _, cx| {
                            forward.update(cx, |c, cx| {
                                c.forward();
                                cx.notify();
                            });
                        }),
                )
                // Вкладки в шапке: второй способ навигации, который держит
                // сам `Shell` (`PanelMode::Over`) — рейки в этом режиме нет
                // вовсе, и переключать раздел больше нечем, кроме как здесь.
                .when(over, |this| {
                    // Вкладки в шапке: важные в полосе, прочие под
                    // бутербродом. Орган ящика — `Tabs`; он же гасит нажатие,
                    // чтобы полоса заголовка не уводила окно вместо выбора.
                    let goto = goto.clone();
                    let mut tabs = okta_ui::Tabs::new("over-tabs").current(
                        Screen::all().iter().position(|(s, _, _)| *s == now).unwrap_or(0),
                    );
                    for (i, (_, name, _)) in Screen::all().iter().enumerate() {
                        // Первые четыре важны, прочие уходят под кнопку: что
                        // важно, знает витрина, а не орган.
                        tabs = if i < 4 {
                            tabs.tab(*name)
                        } else {
                            // Подпись у спрятанного раздела обязательна: в них
                            // ходят редко, и одного имени мало.
                            tabs.more(*name, Screen::all()[i].0.note())
                        };
                    }
                    // Счёт на вкладке: сколько там ждёт человека. Показан на
                    // «Ходе» нарочно — это единственный раздел витрины, где
                    // что-то и правда может ждать.
                    if let Some(at) = Screen::all()
                        .iter()
                        .position(|(s, _, _)| *s == Screen::Progress)
                    {
                        tabs = tabs.count(at, 2);
                    }
                    this.child(
                        // Блок вкладок тянется во всю высоту полосы, а соседние
                        // значки остаются по её середине: `self_stretch` просит
                        // этого только для себя.
                        div().self_stretch().pl(px(8.)).child(tabs.on_select(move |at: &usize, _, cx| {
                            let screen = Screen::all()[*at].0;
                            goto.update(cx, |c, cx| {
                                c.go(screen);
                                cx.notify();
                            });
                        })),
                    )
                })
                // Режим «поверх» — выбор вида, а не вынужденность узким
                // окном: снимает рейку и вешает панель всегда, независимо от
                // того, хватило бы ей места колонкой.
                .child(
                    IconButton::bare("toggle-over", "icons/panel-top.svg")
                        .tooltip(if over {
                            "Вернуть рейку слева"
                        } else {
                            "Снять рейку: вкладки в полосе заголовка"
                        })
                        .on_click(move |_, _, cx| {
                            toggle_over.update(cx, |o, cx| {
                                o.0 = !o.0;
                                cx.notify();
                            });
                        }),
                )
                // Накладка палитры туда-обратно: `install_with` зовётся
                // заново на живом окне — вид правда меняется у всех
                // `Button::primary()` сразу, а не только у «Разрешить» на
                // «Вопросе», и возвращается назад тем же нажатием.
                .child(
                    IconButton::bare(
                        "toggle-overlay",
                        if overlaid {
                            "icons/palette.svg"
                        } else {
                            "icons/droplet-off.svg"
                        },
                    )
                    .tooltip(if overlaid {
                        "Снять накладку палитры"
                    } else {
                        "Наложить палитру: жёлтая основная кнопка"
                    })
                    .on_click(move |_, _, cx| {
                        let next = !overlaid;
                        let result = okta_ui::theme::install_with(
                            cx,
                            if next { Some(PRIMARY_OVERLAY) } else { None },
                        );
                        if let Err(e) = result {
                            println!("{e}");
                        }
                        toggle_overlay.update(cx, |o, cx| {
                            o.0 = next;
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
                    .tooltip(if cx.theme().is_dark() {
                        "Светлая половина"
                    } else {
                        "Тёмная половина"
                    })
                    .on_click(|_, _, cx| toggle_half(cx)),
                )
                // Какая полоса заголовка под всем этим — своя или набора.
                // Витрина переключает их живьём: разница в том, как окно
                // тащится и есть ли справа разворот, и на снимке её не видно.
                .child({
                    let me = me.clone();
                    IconButton::bare("toggle-chrome", "icons/app-window.svg")
                        .tooltip(if standard {
                            "Полоса набора: все три кнопки окна"
                        } else {
                            "Своя полоса: разворот по выбору"
                        })
                        .on_click(move |_, _, cx| {
                            me.update(cx, |bar, cx| {
                                bar.standard = !bar.standard;
                                cx.notify();
                            });
                        })
                })
                // Разворот — по выбору. Выключатель живой и стоит рядом с
                // выбором полосы нарочно: нажав оба, видно, что у полосы
                // набора он не гаснет, а у своей гаснет.
                .child({
                    let me = me.clone();
                    let maximize = self.maximize;
                    IconButton::bare("toggle-maximize", "icons/maximize.svg")
                        .tooltip(if standard {
                            "У полосы набора разворот не гасится: платформа отвечает «можно всё»"
                        } else if maximize {
                            "Снять разворот: окну он не положен"
                        } else {
                            "Вернуть разворот"
                        })
                        .enabled(!standard)
                        .on_click(move |_, _, cx| {
                            me.update(cx, |bar, cx| {
                                bar.maximize = !bar.maximize;
                                cx.notify();
                            });
                        })
                })
                // Поиск живёт в самой полосе заголовка, а не отдельной
                // строкой под ней: строка отняла бы высоту у раздела ради
                // того, чем пользуются урывками. Пока не нужен — он один
                // значок; нажали — строка раскрывается вправо от него.
                // Значок при этом тот же самый: орган свёрнут в него и из
                // него же растёт (`Find::tucked`).
                .child(
                    okta_ui::Find::new(&self.find).tucked(finding, move |window, cx| {
                        let next = !finding;
                        me.update(cx, |c, cx| {
                            c.finding = next;
                            cx.notify();
                        });
                        // Раскрыли — печатать можно сразу. Без этого человек
                        // жмёт лупу и попадает в поле, которое его не
                        // слышит.
                        if next {
                            let handle = find_state.read(cx).focus_handle(cx);
                            window.focus(&handle, cx);
                        }
                    }),
                ),
        )
    }
}

/// Состояние правки имени панели: держит сам зовущий (докстрока `panel.rs`).
/// Два поля, не одна мера — имя и факт, идёт ли правка, разные вопросы
/// (`renaming` ли сейчас и каким ТЕКСТОМ панель подписана, пока правки нет).
struct PanelName {
    title: SharedString,
    renaming: bool,
}

/// Правая панель: показывает строй панели, закрывается по-настоящему и
/// правит имя на месте — все три состояния `Panel` сразу.
struct Side {
    open: Entity<PanelOpen>,
    /// Форма заведения — второй вид панели: см. [`Side::render`].
    making: Entity<PanelNew>,
    name: Entity<PanelName>,
    name_field: Entity<InputState>,
    /// Поля формы заведения — по одному на каждый род поля.
    new_host: Entity<InputState>,
    new_path: Entity<InputState>,
    new_secret: Entity<InputState>,
    new_port: Entity<InputState>,
    /// Что выбрано в «Профиле» — место в списке. Держит витрина: орган
    /// `Sel` своего состояния не держит.
    new_profile: Option<usize>,
    /// Какая доля переключателя рода выбрана в форме заведения.
    new_rod: usize,
}

impl Render for Side {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // **Панель бывает двух видов, и оба показаны здесь.** Второй —
        // ЗАВЕДЕНИЕ: в нём поля ввода, меню нет (над чем его открывать, если
        // предмета ещё нет), возврата нет (возвращаться некуда), а внизу
        // пара «Отмена» и «Создать». Это законное исключение из правила «одна
        // значимая кнопка справа» — отказ занимает место возврата.
        if self.making.read(cx).0 {
            let cancel = self.making.clone();
            let create = self.making.clone();
            let shut_new = self.making.clone();
            let rod = self.new_rod;
            return okta_ui::Panel::new("Новый сервер")
                // Крестик есть у ВСЯКОЙ панели (решение владельца 25.12):
                // он убирает панель с глаз, а «Отмена» отказывается от
                // набранного. Разные дела, и одно другим не заменяется.
                .on_close(move |_, _, cx| {
                    shut_new.update(cx, |m, cx| {
                        m.0 = false;
                        cx.notify();
                    });
                })
                .second(Button::new("cancel-new", "Отмена").foot().on_click(
                    move |_, _, cx| {
                        cancel.update(cx, |m, cx| {
                            m.0 = false;
                            cx.notify();
                        });
                    },
                ))
                .action(Button::new("create-new", "Создать").primary().foot().on_click(
                    move |_, _, cx| {
                        create.update(cx, |m, cx| {
                            m.0 = false;
                            cx.notify();
                        });
                    },
                ))
                // Все роды поля формы стоят здесь разом — иначе зовущий не
                // узнает, что они есть, и соберёт своё (так и вышло у окна
                // 1c-connect).
                .child(
                    v_flex()
                        .gap_4()
                        .child(okta_ui::Field::new("Адрес", &self.new_host).mono(true))
                        .child(
                            okta_ui::Field::new("Папка проекта", &self.new_path)
                                .mono(true)
                                // Выбор папки — готовый жест ящика: он сам
                                // откроет окно выбора и впишет путь сюда же.
                                .pick(okta_ui::Pick::Folder),
                        )
                        .child(okta_ui::Field::new("Пароль", &self.new_secret).secret(true))
                        .child(okta_ui::Field::holding(
                            "Как подключаются",
                            div().flex().child(
                                TabBar::new("new-rod")
                                    .segmented()
                                    .selected_index(rod)
                                    .on_click(cx.listener(|this, i: &usize, _, cx| {
                                        this.new_rod = *i;
                                        cx.notify();
                                    }))
                                    .child("Принимаю")
                                    .child("Подключаюсь"),
                            ),
                        ))
                        .child(okta_ui::Field::holding(
                            "Профиль",
                            okta_ui::Sel::new(
                                "new-profile",
                                ["Разработчик", "Бизнес-пользователь"],
                                self.new_profile,
                            )
                            .hint("Выберите профиль")
                            .on_pick(cx.listener(|this, at: &usize, _, cx| {
                                this.new_profile = Some(*at);
                                cx.notify();
                            })),
                        ))
                        .child(okta_ui::Field::new("Порт", &self.new_port).mono(true)),
                )
                .into_any_element();
        }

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

        let state = self.name.read(cx);
        let renaming = state.renaming;
        let title = state.title.clone();
        let start_rename = self.name.clone();
        let accept_rename = self.name.clone();
        let cancel_rename = self.name.clone();

        okta_ui::Panel::new(title)
            .crumb("служба хоста · srvd.service")
            .menu(
                okta_ui::Menu::new("panel-menu")
                    // ⋮ стоит у правого края шапки: меню растёт влево, иначе
                    // уехало бы за край панели.
                    .right()
                    .item("Опросить сейчас", |_, _| {})
                    .item("Открыть журнал службы", |_, _| {})
                    .line()
                    .danger("Удалить сервер", |_, _| {}),
            )
            .on_close(move |_, _, cx| on_close(cx))
            .on_back(move |_, _, cx| on_back(cx))
            .renaming(renaming)
            .name_field(&self.name_field)
            .on_rename_start(move |_, _, cx| {
                start_rename.update(cx, |s, cx| {
                    s.renaming = true;
                    cx.notify();
                });
            })
            .on_rename(move |value, _, cx| {
                accept_rename.update(cx, |s, cx| {
                    s.title = value.clone();
                    s.renaming = false;
                    cx.notify();
                });
            })
            .on_rename_cancel(move |_, _, cx| {
                cancel_rename.update(cx, |s, cx| {
                    s.renaming = false;
                    cx.notify();
                });
            })
            .action(Button::new("run", "Запустить").primary().foot())
            .child(
                v_flex()
                    .gap_3()
                    .child(section("Что произошло", cx))
                    .child(div().text_size(theme::size::NOTE).child(
                        "Машина перезагружена в 03:40. Служба не запустилась, и запускать \
                         её после загрузки некому: задача сторожа не заведена.",
                    ))
                    .child(section("Из чего поднята", cx))
                    .child(
                        Rows::new()
                            .row(Row::new("Размещение").value("служба хоста"))
                            .row(Row::new("Юнит").value("srvd.service"))
                            .row(Row::new("Слушает").value("8443")),
                    ),
            )
            .into_any_element()
    }
}

/// Показать орган ВМЕСТЕ с зовом, которым он показан.
///
/// **Одна мера.** Код под видом — это не вторая запись того же: `stringify!`
/// печатает то самое выражение, которое тут же и выполняется. Разойтись им
/// нечем. Написанная рядом строка-двойник разошлась бы при первой же правке,
/// и витрина начала бы врать — ровно тот разряд, за который этот ящик ругают.
///
/// Первым доводом — что человек этим делает, а не как орган называется:
/// читающий ищет по действию.
macro_rules! demo {
    ($what:literal, $e:expr) => {
        shown($what, readable(stringify!($e)), $e)
    };
}

/// Приводит `stringify!` в читаемый вид.
///
/// Разборщик печатает лексемы через пробел (`okta_ui :: Field :: new ("Имя")`),
/// и копировать такое неудобно. Склейка чинит только то, что развёл сам
/// разборщик: пути, точки, скобки, запятые. **Внутри кавычек не трогается
/// ничего** — там пробелы настоящие, и слова экрана ими и разделены.
fn readable(raw: &str) -> String {
    const BACKSLASH: u32 = 92;
    // Два набора, а не один: перед запятой пробела не нужно, а ПОСЛЕ неё —
    // нужно. Одним набором на оба случая получалось `new("Путь",&self.path)`.
    let no_space_before = |c: char| matches!(c, '.' | ',' | ')' | ']' | ';' | '!' | ':');
    let no_space_after = |c: char| matches!(c, '.' | '(' | '[' | ':' | '&' | '!');
    let word = |c: char| c.is_alphanumeric() || c == '_';

    let mut out = String::with_capacity(raw.len());
    let mut in_string = false;
    let mut escaped = false;
    let mut rest = raw.chars().peekable();
    while let Some(c) = rest.next() {
        if in_string {
            out.push(c);
            escaped = !escaped && c as u32 == BACKSLASH;
            if !escaped && c == '"' {
                in_string = false;
            }
            continue;
        }
        match c {
            '"' => {
                in_string = true;
                out.push(c);
            }
            // Пробел снимаем только возле знака, которому он не нужен.
            ' ' => {
                let next = rest.peek().copied().unwrap_or(' ');
                let prev = out.chars().last().unwrap_or(' ');
                // Скобка после имени — это зов или указатель места, и
                // пробела там не бывает. Скобка после запятой — довод,
                // и пробел перед ней настоящий.
                let opens_a_call = matches!(next, '(' | '[') && word(prev);
                if !(no_space_before(next) || no_space_after(prev) || opens_a_call) {
                    out.push(' ');
                }
            }
            _ => out.push(c),
        }
    }
    out
}

/// Один образец витрины: что им делают, как он выглядит, каким зовом сделан.
///
/// **Образец — единица витрины, а не экран.** Человек ищет не «раздел
/// Формы», а «как сделать поле с выбором файла»; по этим трём полям он и
/// ищется. Поэтому поиск фильтрует образцы, а не экраны.
struct Demo {
    what: SharedString,
    code: String,
    view: gpui::AnyElement,
    /// Чего здесь НЕ делать и почему. Отвергнутое, названное вслух: иначе
    /// его предложат заново — так уже было с перевёрнутой трапецией и с
    /// третьей формой кнопки у поля.
    why: Option<SharedString>,
}

fn shown(what: &str, code: String, view: impl IntoElement) -> Demo {
    Demo {
        what: what.into(),
        code,
        view: view.into_any_element(),
        why: None,
    }
}

impl Demo {
    /// Чего тут не делать. Одной строкой, с причиной.
    fn why(mut self, why: impl Into<SharedString>) -> Self {
        self.why = Some(why.into());
        self
    }

    /// Подходит ли образец под искомое. Ищем и по делу, и по зову: человек
    /// может помнить имя органа, а может — только то, что им делают.
    fn matches(&self, needle: &str) -> bool {
        let needle = needle.trim().to_lowercase();
        needle.is_empty()
            || self.what.to_lowercase().contains(&needle)
            || self.code.to_lowercase().contains(&needle)
    }

    fn render(self, cx: &App) -> gpui::AnyElement {
        v_flex()
            .w_full()
            .pt_4()
            .gap_2()
            .child(
                div()
                    .text_size(theme::size::LABEL)
                    .text_color(theme::caption(cx))
                    .child(self.what),
            )
            .child(self.view)
            .child(okta_ui::Code::new(
                gpui::SharedString::from(self.code.clone()),
                self.code,
            ))
            .children(self.why.map(|why| {
                okta_ui::Notice::new(Mark::Warn, why)
            }))
            .into_any_element()
    }
}

/// Страница витрины: образцы подряд, с отбивкой снизу под подвал.
fn page(demos: Vec<Demo>, needle: &str, cx: &App) -> gpui::AnyElement {
    let shown: Vec<_> = demos
        .into_iter()
        .filter(|demo| demo.matches(needle))
        .collect();
    if shown.is_empty() {
        return okta_ui::Blank::new("Ничего не найдено")
            .note(format!("Ни один образец не поминает «{needle}» ни делом, ни зовом"))
            .into_any_element();
    }
    v_flex()
        .pb(px(24.))
        .children(shown.into_iter().map(|demo| demo.render(cx)))
        .into_any_element()
}

/// Подзаголовок внутри СОДЕРЖИМОГО панели: «Что произошло», «Из чего
/// поднята». К образцам витрины отношения не имеет — те подписывает сам
/// [`Demo`].
fn section(text: &str, cx: &App) -> impl IntoElement {
    div()
        .pt_4()
        .pb_1()
        .text_size(theme::size::LABEL)
        .text_color(theme::caption(cx))
        .child(text.to_string())
}

struct Work {
    current: Entity<Current>,
    open: Entity<PanelOpen>,
    /// Та же сущность, что у [`Side`]: отсюда форму заведения открывают.
    making: Entity<PanelNew>,
    /// Раскрыто ли «Дополнительно». Открытость держит вызывающий: органы
    /// набора управляемые, своего состояния у них нет.
    more_open: bool,
    /// Какая доля переключателя выбрана.
    rod: usize,
    /// Раскрыт ли узел дерева. Держит вызывающий — орган своего не помнит.
    srv_open: bool,
    /// Раскрыты ли роды подключения и какие соединения включены. Держит
    /// вызывающий: и узел, и полоз своего состояния не помнят.
    kind_open: [bool; 2],
    live: [bool; 3],
    /// Положение полоза чипа-свича. Чип своего состояния не держит и сам
    /// себя не переключает (докстрока `Chip::switch`) — решает вызывающий.
    chip_switch: bool,
    /// Положение свича у чипа, который ещё и нажимается. Своё — иначе два
    /// разных чипа делили бы одно положение, и это была бы вторая мера
    /// одного факта на ровном месте.
    chip_switch_open: bool,
    /// Ответ на `Ask`: `None` — вопрос ещё на экране, иначе исход.
    ask_answered: Option<bool>,
    find: Entity<InputState>,
    host: Entity<InputState>,
    user: Entity<InputState>,
    cred: Entity<InputState>,
    mount: Entity<InputState>,
    smb: Entity<InputState>,
    encoding: Entity<InputState>,
    /// Что выбрано в «Области поиска» — место в списке.
    scope: Option<usize>,
    /// Что ищут лупой в шапке. Та же сущность, что у [`Bar`]: искомое — один
    /// факт, и второй его носитель разошёлся бы с первым молча.
    search: Entity<InputState>,
    /// Пароль в образце: своё поле, не общее с формой заведения — иначе два
    /// образца на одном экране показывали бы одно и то же значение.
    secret: Entity<InputState>,
    /// Заведомо длинное значение: образец края, а не удобства.
    long: Entity<InputState>,
    /// Пустое поле для образца «без него дело не пойдёт».
    empty: Entity<InputState>,
    /// Скрыты ли знаки пароля. Держит витрина: орган своего не помнит.
    secret_hidden: bool,
}

impl Render for Work {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let needle = self.search.read(cx).value().to_string();
        // Пока ищут — показываем образцы ВСЕЙ витрины, а не одного раздела.
        // Иначе поиск отвечает «ничего не найдено» на то, что лежит
        // разделом правее, и человек решает, что органа нет. Ровно эта
        // ошибка и завела в окне 1c-connect вторую форму: не нашли — значит
        // нет.
        if !needle.trim().is_empty() {
            return page(self.everything(cx), &needle, cx);
        }
        match self.current.read(cx).now {
            Screen::Lists => page(self.lists(cx), &needle, cx),
            Screen::Progress => page(progress(), &needle, cx),
            Screen::Forms => page(self.forms(cx), &needle, cx),
            Screen::Tree => page(self.tree_screen(cx), &needle, cx),
            Screen::Entry => page(self.entry_screen(cx), &needle, cx),
            Screen::Panel => page(self.panel_screen(cx), &needle, cx),
            Screen::Ask => page(self.ask_screen(cx), &needle, cx),
        }
    }
}

impl Work {
    /// Все образцы витрины подряд — то, по чему идёт поиск.
    ///
    /// Собирается каждый раз заново и целиком: витрина мала, а список,
    /// собранный один раз и запомненный, разошёлся бы с экранами при первой
    /// же правке.
    fn everything(&self, cx: &mut Context<Self>) -> Vec<Demo> {
        let mut all = self.lists(cx);
        all.extend(progress());
        all.extend(self.forms(cx));
        all.extend(self.tree_screen(cx));
        all.extend(self.entry_screen(cx));
        all.extend(self.panel_screen(cx));
        all.extend(self.ask_screen(cx));
        all
    }

    /// Экран «Перечни»: чип во всех состояниях, группа, плотные строки.
    fn lists(&self, cx: &mut Context<Self>) -> Vec<Demo> {
        let switch_on = self.chip_switch;
        let open = self.open.clone();
        let open_now = self.open.read(cx).0;
        vec![
            demo!(
                "Показать запись списка с её состоянием",
                Block::bare()
                    .child(Chip::new("c1", "Сделано").mark(Mark::Ok).note("шлюз на хосте · 5 контейнеров").chevron(true).on_click(|_, _, _| {}))
                    .child(Chip::new("c2", "Разошлось").mark(Mark::Warn).note("было srv-01, стало srv.example.test").chevron(true).on_click(|_, _, _| {}))
                    .child(Chip::new("c3", "Сломано").mark(Mark::Bad).note("не отвечает на 8443").chevron(true).on_click(|_, _, _| {}))
                    .child(Chip::new("c4", "Идёт работа").mark(Mark::Busy).note("загружено 3 образа из 5").chevron(true).on_click(|_, _, _| {}))
                    .child(Chip::new("c5", "Неприменимо").mark(Mark::Off).note("только для машины с Linux").chevron(true).on_click(|_, _, _| {}))
            ),
            demo!(
                "Показать запись, у которой нет состояния, панели или того и другого",
                Block::bare()
                    .child(Chip::new("c6", "Запись без отметки").note("перечисление, а не приговор").chevron(true).on_click(|_, _, _| {}))
                    .child(Chip::new("c7", "Без стрелки").mark(Mark::Ok).note("панели у этой записи нет"))
                    .child(Chip::new("c8", "Выбранный").mark(Mark::Ok).note("его панель открыта справа").chevron(true).on_click(|_, _, _| {}).current(true))
            ),
            demo!(
                "Включить и выключить запись прямо в списке",
                Block::bare().child(
                    Chip::new("c-switch", "Автозапуск агента")
                        .note(if switch_on { "включён" } else { "выключен" })
                        .switch(switch_on)
                        .on_switch(cx.listener(|this, on: &bool, _, cx| {
                            this.chip_switch = *on;
                            cx.notify();
                        }))
                )
            )
            .why("Своего положения чип не держит и сам себя не переключает: его ставит вызывающий"),
            demo!(
                "Дать записи и свич, и открытие панели — два разных жеста",
                Block::bare().child(
                    Chip::new("c-switch-open", "Бухгалтерия")
                        .note(if open_now { "панель открыта справа" } else { "нажмите строку — откроется панель" })
                        .current(open_now)
                        .switch(self.chip_switch_open)
                        .on_switch(cx.listener(|this, on: &bool, _, cx| {
                            this.chip_switch_open = *on;
                            cx.notify();
                        }))
                        .on_click(move |_, _, cx| {
                            open.update(cx, |o, cx| {
                                o.0 = !o.0;
                                cx.notify();
                            });
                        })
                )
            )
            .why("Стрелки у такой записи нет: место справа занял свич, и два знака подряд читались бы как один"),
            demo!(
                "Дать записи действие, которое имеет смысл ровно сейчас",
                Block::bare().child(
                    Chip::new("c-action", "Выгрузка из 1С")
                        .mark(Mark::Busy)
                        .note("идёт третью минуту")
                        .action(okta_ui::Button::new("c-cancel", "Прервать"))
                        .switch(true)
                        .on_switch(|_, _, _| {})
                        .switch_hint("Нельзя переключить: идёт выгрузка")
                        .switch_locked(true)
                )
            )
            .why("Слот один и только для дела этой строки: «Открыть» и «Настроить» живут в панели, которую чип и открывает. Запертый полоз обязан называть причину — молчание в ответ на нажатие читается поломкой"),
            demo!(
                "Перечислить пары «что — сколько», которые читают, а не нажимают",
                Rows::new()
                    .row(Row::new("Ядро").value("6.18.38-astra"))
                    .row(Row::new("Свободно").value("57 ГБ"))
                    .row(Row::new("Права администратора").value("есть"))
                    .row(Row::new("Комплект").value(r"C:\dev\example-app\target\debug").wrap(true))
                    .row(
                        Row::new("Примечание")
                            .value("Значение здесь — обычная проза с переносом по словам, а не путь и не число: моноширинный ей не идёт.")
                            .prose(true)
                    )
            ),
            demo!(
                "Сказать, работает ли что-то",
                v_flex()
                    .gap_2()
                    .child(Sign::new(Mark::Ok, "Работает"))
                    .child(Sign::new(Mark::Bad, "Не работает"))
                    .child(Sign::new(Mark::Off, "Не проверялось"))
            )
            .why("Цветного кружка тут нет: состояние говорит знаком И словом, иначе тому, кто цвет различает плохо, не сказано ничего"),
            demo!(
                "Выдержать длинное пояснение, не сломав строй",
                Block::bare().child(
                    Chip::new("c-long", "Соединение с очень длинным именем площадки")
                        .mark(Mark::Warn)
                        .note("было srv-01.example.test, стало srv-01.obmen.proekty.example.test — имя сервера изменилось после переезда в другой домен")
                        .chevron(true)
                        .on_click(|_, _, _| {})
                )
            )
            .why("Длинное проверяется на 680 точках — ширине самого окна. На просторных 1200 оно помещается, и образец не доказывает ничего"),
            demo!(
                "Дать сверить ключ и дать скопировать его",
                v_flex()
                    .gap_3()
                    .child(okta_ui::Key::new("Отпечаток корня", "3f:a1:9c:2e:77:0b"))
                    .child(okta_ui::Key::new("Код подключения", "7f3a-c91b-44de").copyable())
            )
            .why("Копирование даётся тому, что человек ПЕРЕНОСИТ. Отпечаток сверяют глазами, и кнопка копирования рядом с ним зовёт переносить то, что надо сличать"),
            demo!(
                "Отбить вторую группу от первой",
                v_flex()
                    .child(
                        Block::new("Первая группа")
                            .child(Chip::new("g1", "Запись").note("линии сверху у первой нет"))
                    )
                    .child(
                        Block::new("Вторая группа")
                            .first(false)
                            .child(Chip::new("g2", "Запись").note("а у этой есть — ей есть от чего отбиваться"))
                    )
            ),
            demo!(
                "Сказать, что список пуст, и что с этим делать",
                Block::bare().child(
                    okta_ui::Blank::new("Соединений пока нет")
                        .note("Заведите первое — оно появится в этом списке и останется тут после перезапуска")
                        .action(Button::new("blank-new", "Завести соединение").primary())
                )
            ),
            demo!(
                "Спросить пустотой: какую роль берёт на себя эта машина",
                Block::bare().child(
                    okta_ui::Blank::new("Соединений пока нет")
                        .action(Button::new("role-dial", "Подключаюсь сам — у меня есть код").full())
                        .second(
                            Button::new("role-accept", "Принимаю подключения — код выдаю я").full()
                        )
                )
            )
            .why("Главного среди двух ответов нет: это вопрос, а не действие с запасным путём. Если один из двух главный — второго не бывает"),
            demo!(
                "Сказать, что искали и не нашли",
                Block::bare().child(okta_ui::Blank::new("Ничего не найдено"))
            ),
            demo!(
                "Прокрутить длинный список",
                div()
                    .w_full()
                    .h(px(150.))
                    .border_1()
                    .border_color(cx.theme().border.opacity(0.6))
                    .rounded(cx.theme().radius)
                    .flex()
                    .child(
                        okta_ui::Scroll::new("scroll-demo").child(
                            v_flex().px(px(10.)).children((1..=14).map(|n| {
                                okta_ui::LogLine::new(
                                    format!("16:5{}:0{}", n % 10, n % 10),
                                    if n % 4 == 0 { Mark::Bad } else { Mark::None },
                                    format!("строка журнала номер {n} — её видно только прокруткой"),
                                )
                            }))
                        )
                    )
            )
            .why("Высоту коробке назначает вызывающий: у самого органа её нет, он занимает, сколько дали"),
            demo!(
                "Прокрутить внутри коробки, у которой своё поле справа",
                div()
                    .w_full()
                    .h(px(120.))
                    .pr(px(okta_ui::GUTTER))
                    .border_1()
                    .border_color(cx.theme().border.opacity(0.6))
                    .rounded(cx.theme().radius)
                    .flex()
                    .child(
                        okta_ui::Scroll::new("scroll-flush").flush().child(
                            v_flex().pl(px(10.)).children((1..=10).map(|n| {
                                Row::new(format!("Строка {n}")).value("значение")
                            }))
                        )
                    )
            )
            .why("Без `flush()` поля складываются, и содержимое уезжает от края вдвое дальше соседей. С ним полоса встаёт в поле родителя"),
        ]
    }
}

/// Экран «Ход работы»: шаги обряда, полосы, журнал, тревога и замечание.
fn progress() -> Vec<Demo> {
    vec![
        demo!(
            "Показать, где мы в длинном обряде",
            v_flex()
                .child(
                    Step::new("1", "Паспорт машины", Stage::Done)
                        .note("ядро 6.18.38 · 57 ГБ свободно"),
                )
                .child(Step::new("2", "Загрузка образов", Stage::Now).note("3 из 5 · backend-img"))
                .child(Step::new("3", "Корень удостоверяющего центра", Stage::Ahead).note("ждёт"))
        )
        .why("Цветных кружков у шагов нет: место на шкале говорит номер, насыщенность и линейка слева"),
        demo!(
            "Показать долю сделанного",
            v_flex()
                .gap_3()
                .child(Share::new(0.6, "3 из 5"))
                .child(Share::new(1.0, "5 из 5"))
        )
        .why("Полосу без числа не ставить: видно долю, но не видно, доля чего"),
        demo!(
            "Показать, что дело идёт, когда доли нет",
            v_flex()
                .gap_3()
                .child(okta_ui::Pace::new(true))
                .child(okta_ui::Pace::new(false))
        )
        .why("Второй орган, а не вид доли: у доли число обязательно, а git-обмен его не знает. В покое остаётся линия — высота не прыгает"),
        demo!(
            "Вести журнал: подпись дня, дело, строки под ним",
            v_flex()
                .child(LogLine::day("Сегодня"))
                .child(LogLine::head("Выгрузка из 1С", "16:51"))
                .child(LogLine::new("16:51:01", Mark::None, "паспорт машины снят"))
                .child(LogLine::new("16:51:04", Mark::Ok, "образы загружены"))
                .child(LogLine::new("16:51:09", Mark::Bad, "комплект не выбран"))
        )
        .why("Три формы — один орган: подписи делят сплошной лист на куски, и порознь они разъезжаются в кегле и отбивке"),
        demo!(
            "Сказать о беде: замечание и тревога",
            v_flex()
                .gap_2()
                .child(Notice::new(
                    Mark::Warn,
                    "Имя папки занято. Подпись взята по родительской папке; внутри службы она должна быть своя.",
                ))
                .child(Notice::new(
                    Mark::Bad,
                    "Права сотрудника на документ не проверяются. Спросивший получит ответ из любого документа этой службы.",
                ))
        )
        .why("Про хорошее и про ход дела замечанием не говорят — для этого есть журнал и полоса"),
    ]
}

impl Work {
    /// Экран «Формы»: поля, выбор, переключатель рода, свёрнутое, файл.
    fn forms(&self, cx: &mut Context<Self>) -> Vec<Demo> {
        let t = cx.theme();
        let open = self.more_open;
        let rod = self.rod;

        vec![
            demo!(
                "Спросить путь к файлу и дать выбрать его окном системы",
                okta_ui::Field::new("Путь рабочего места", &self.cred)
                    .mono(true)
                    .pick(okta_ui::Pick::File)
            )
            .why("Кнопка у поля слитная и со значком — это первая из двух законных форм. Кнопка со словом через зазор — третья, и её не бывает"),
            demo!(
                "Спросить значение",
                okta_ui::Field::new("Путь на машине", &self.mount).mono(true)
            )
            .why("Подпись стоит НАД полем: слева она съедает ширину у значения, а в окне 680 точек её и так мало"),
            demo!(
                "Сказать, что без этого поля дело не пойдёт",
                okta_ui::Field::new("Папка проекта", &self.empty).needed(true)
            )
            .why("Красится ПОДПИСЬ, а не рамка: красное поле читается «ошибка в том, что набрано», а здесь не набрано ничего. Звёздочки нет — она говорит «обязательно» всегда, и к концу формы глаз её не видит"),
            demo!(
                "Спросить пароль и дать его посмотреть",
                okta_ui::Field::new("Пароль", &self.secret)
                    .secret(true)
                    .hidden(self.secret_hidden)
                    .on_reveal(cx.listener(|this, hide: &bool, window, cx| {
                        this.secret_hidden = *hide;
                        this.secret.update(cx, |s, cx| s.set_masked(*hide, window, cx));
                        cx.notify();
                    }))
            )
            .why("Скрытость держит приложение, а не орган: набор своей наружу не отдаёт вовсе. Глазка нет, пока не дали `on_reveal` — кнопка, которая обещает показать пароль и не показывает, хуже отсутствующей"),
            demo!(
                "Дать действие на всю ширину — вторая законная форма кнопки",
                Button::new("check-path", "Проверить путь").full()
            ),
            demo!(
                "Показать, что действие сейчас нельзя",
                h_flex()
                    .gap(px(7.))
                    .child(Button::new("save-can", "Сохранить").primary())
                    .child(Button::new("save-cant", "Сохранить").primary().enabled(false))
                    .child(
                        okta_ui::IconButton::bare("refresh-cant", "icons/refresh-cw.svg")
                            .tooltip("Опросить сейчас")
                            .enabled(false)
                    )
            )
            .why("Запрет говорит сама кнопка, а не её исчезновение: исчезнувшую кнопку человек ищет, думая, что ослеп. Выключенная ГЛАВНАЯ теряет заливку: приглушённая надпись на жёлтом нечитаема, да и ярко-жёлтая кнопка обещала бы главное действие, которого сейчас нет"),
            demo!(
                "Показать, что дело этой кнопки уже идёт",
                h_flex()
                    .gap(px(7.))
                    .child(Button::new("op-idle", "Проверить").primary())
                    .child(Button::new("op-busy", "Проверить").primary().busy(true))
            )
            .why("Многоточие — тот же знак «идёт работа», что у отметки и в журнале. Крутящегося кружка нет: он обещал бы, что ход виден здесь, а ход виден полосой доли — там, где у него есть число"),
            demo!(
                "Сказать цену нажатия ДО щелчка",
                Button::new("reissue", "Перевыпустить ключ")
                    .full()
                    .tooltip("Старый ключ перестанет работать: клиентам придётся выдать новый")
            )
            .why("Это не имя кнопки — имя написано на ней. Подсказка говорит, чего нажатие будет стоить: фразой на кнопке это не напишешь, а после нажатия узнавать поздно"),
            demo!(
                "Выдержать длинное значение, не сломав строй",
                v_flex()
                    .gap_3()
                    .child(okta_ui::Field::new("Путь, который длиннее окна", &self.long).mono(true))
                    .child(
                        okta_ui::Sel::new(
                            "sel-long",
                            [
                                "Короткий",
                                "Очень длинное название площадки, которое в коробку целиком не помещается никак",
                            ],
                            Some(1)
                        )
                        .on_pick(|_, _, _| {})
                    )
            )
            .why("Проверяется на 680 точках — ширине самого окна. На просторных 1200 длинное помещается, и образец не доказывает ничего"),
            demo!(
                "Дать выбрать род из двух-трёх",
                div().flex().child(
                    TabBar::new("rod")
                        .segmented()
                        .selected_index(rod)
                        .on_click(cx.listener(|this, i: &usize, _, cx| {
                            this.rod = *i;
                            cx.notify();
                        }))
                        .child("Билет Kerberos")
                        .child("Пароль")
                )
            )
            .why("Орган набора, а не две крашеные коробки: он переключается, ходит стрелками и знает своё выбранное. Ширину держит по содержимому — растянутый во всю колонку оставляет пустой хвост подложки"),
            demo!(
                "Дать выбрать одно из многих",
                okta_ui::Sel::new(
                    "scope",
                    ["По файловым серверам", "По службам MCP", "По всей машине"],
                    self.scope
                )
                .on_pick(cx.listener(|this, at: &usize, _, cx| {
                    this.scope = Some(*at);
                    cx.notify();
                }))
            ),
            demo!(
                "Показать выбор, в котором ещё ничего не выбрано",
                okta_ui::Sel::new("scope-empty", ["Разработчик", "Бизнес-пользователь"], None)
                    .hint("Выберите профиль")
                    .on_pick(|_, _, _| {})
            )
            .why("Подсказка приглушена, значение — в полную силу: иначе «Выберите профиль» читается как название профиля"),
            demo!(
                "Включить и выключить что-то одно",
                Block::bare()
                    .child(
                        okta_ui::Toggle::new("t-live", "Соединение живо", self.chip_switch)
                            .note("Пока включено, звонить может любая сторона")
                            .on_switch(cx.listener(|this, on: &bool, _, cx| {
                                this.chip_switch = *on;
                                cx.notify();
                            }))
                    )
                    .child(
                        okta_ui::Toggle::new("t-auto", "Запускать при входе", false)
                            .on_switch(|_, _, _| {})
                    )
            )
            .why("Полоз всегда справа: глаз ищет положения по одному столбцу у правого края"),
            demo!(
                "Дать готовый текст, который переносят к себе целиком",
                okta_ui::Code::new(
                    "code-demo",
                    r"1c-connect serve --config C:\ProgramData\1c-connect\1c-connect.toml"
                )
            ),
            demo!(
                "Показать путь, который читают, а не правят",
                h_flex()
                    .w_full()
                    .gap(px(10.))
                    .items_center()
                    .p(px(9.))
                    .rounded(t.radius)
                    .border_1()
                    .border_color(t.border)
                    .bg(t.popover)
                    .child(Icon::empty().path("icons/file.svg").size(px(15.)))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .font_family(theme::MONO)
                            .text_size(theme::size::NOTE)
                            .child("mount error(112): Host is down")
                    )
            )
            .why("Скругление то же, что у поля рядом: два разных у соседних коробок читаются как две разные вещи"),
            demo!(
                "Спрятать редкие настройки под «Дополнительно»",
                Collapsible::new()
                    .open(open)
                    .motion_id("more")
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
                            .text_color(theme::caption(cx))
                            .hover(|s| s.text_color(t.foreground))
                            .focus_visible(|s| s.text_color(t.foreground))
                            .child(
                                Icon::empty()
                                    .path(if open { "icons/chevron-down.svg" } else { "icons/chevron-right.svg" })
                                    .size(px(14.))
                            )
                            .child(div().text_size(theme::size::NOTE).child("Дополнительно"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.more_open = !this.more_open;
                                cx.notify();
                            }))
                    )
                    .content(
                        v_flex()
                            .w_full()
                            .gap_2()
                            .pb_2()
                            .child(okta_ui::Field::new("Версия SMB", &self.smb))
                            .child(okta_ui::Field::new("Кодировка имён", &self.encoding))
                    )
            )
            .why("`w_full` у содержимого обязателен: само по себе оно шириной с текст, и поля внутри сжимаются, хотя такие же поля выше идут во всю колонку"),
        ]
    }

    /// Экран «Дерево и доступ»: узел с листьями и цепочка доступа.
    fn tree_screen(&self, cx: &mut Context<Self>) -> Vec<Demo> {
        let open = self.srv_open;
        let kind_open = self.kind_open;
        let live = self.live;
        vec![
            demo!(
                "Показать соединения деревом и включать их прямо в нём",
                v_flex()
                    .child(
                        okta_ui::Srv::new("kind-base", "База здесь")
                            .note("2 соединения · живым может быть одно")
                            .open(kind_open[0])
                            .on_toggle(cx.listener(|this, _, _, cx| {
                                this.kind_open[0] = !this.kind_open[0];
                                cx.notify();
                            }))
                            .child(
                                okta_ui::Leaf::new("c-1", "Бухгалтерия")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.open.update(cx, |o, cx| {
                                            o.0 = true;
                                            cx.notify();
                                        });
                                    }))
                                    .note("1С:Предприятие · УНФ")
                                    .mark(Mark::Ok)
                                    .switch(live[0])
                                    .on_switch(cx.listener(|this, on: &bool, _, cx| {
                                        this.live[0] = *on;
                                        cx.notify();
                                    }))
                                    .current(true),
                            )
                            .child(
                                okta_ui::Leaf::new("c-2", "Склад")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.open.update(cx, |o, cx| {
                                            o.0 = true;
                                            cx.notify();
                                        });
                                    }))
                                    .note("1С:Предприятие · УТ")
                                    .mark(Mark::Warn)
                                    .switch(live[1])
                                    .on_switch(cx.listener(|this, on: &bool, _, cx| {
                                        this.live[1] = *on;
                                        cx.notify();
                                    })),
                            ),
                    )
                    .child(
                        okta_ui::Srv::new("kind-remote", "База на том компьютере")
                            .note("1 соединение")
                            .open(kind_open[1])
                            .on_toggle(cx.listener(|this, _, _, cx| {
                                this.kind_open[1] = !this.kind_open[1];
                                cx.notify();
                            }))
                            .child(
                                okta_ui::Leaf::new("c-3", "Ноутбук Петрова")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.open.update(cx, |o, cx| {
                                            o.0 = true;
                                            cx.notify();
                                        });
                                    }))
                                    .note("агентский клиент")
                                    .mark(Mark::Off)
                                    .switch(live[2])
                                    .on_switch(cx.listener(|this, on: &bool, _, cx| {
                                        this.live[2] = *on;
                                        cx.notify();
                                    })),
                            ),
                    )
            )
            .why("Род — узел, соединение — лист. Отметка и свич стоят на листе, а не на узле: включают соединение, а не род"),
            demo!(
                "Показать папки деревом: узел раскрывается, лист открывает панель",
                v_flex()
                    .child(
                        okta_ui::Srv::new("srv-otk", "Документы ОТК")
                            .note("glossa-docs-otk · 9801 · 12 корпусов")
                            .open(open)
                            .on_toggle(cx.listener(|this, _, _, cx| {
                                this.srv_open = !this.srv_open;
                                cx.notify();
                            }))
                            .child(
                                okta_ui::Leaf::new("l1", "Договоры")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.open.update(cx, |o, cx| {
                                            o.0 = true;
                                            cx.notify();
                                        });
                                    }))
                                    .note(r"\\fs01\otk\dogovory")
                                    .value("4 812")
                                    .current(true),
                            )
                            .child(
                                okta_ui::Leaf::new("l2", "Акты")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.open.update(cx, |o, cx| {
                                            o.0 = true;
                                            cx.notify();
                                        });
                                    }))
                                    .note(r"\\fs01\otk\akty")
                                    .value("2 140"),
                            )
                            .child(
                                okta_ui::Leaf::new("l3", "Чертежи")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.open.update(cx, |o, cx| {
                                            o.0 = true;
                                            cx.notify();
                                        });
                                    }))
                                    .note(r"D:\ОТК\Чертежи")
                                    .value("5 456"),
                            ),
                    )
                    .child(
                        okta_ui::Srv::new("srv-buh", "Бухгалтерия")
                            .note("glossa-docs-buh · 9802 · 3 корпуса")
                            .on_toggle(|_, _, _| {})
                    )
            ),
            demo!(
                "Показать, кто это в итоге увидит",
                okta_ui::Flow::new()
                    .link("Папка на файловом сервере", Some(r"\\fs03\proekty"), true)
                    .step(
                        "↓",
                        "Служба читает её под учётной записью idx-svc@EXAMPLE.TEST. Что доступно этой записи, то и попадёт в поиск: запись с доступом ко всем папкам сервера отдаст в поиск всё.",
                    )
                    .link(
                        "Службы поиска ещё нет",
                        Some("папка добавляется без корпуса"),
                        false,
                    )
            ),
            demo!(
                "Дать перейти к записи прямо из цепочки",
                okta_ui::Flow::new()
                    .link_to(
                        "Бухгалтерия",
                        Some("1С:Предприятие · УНФ"),
                        false,
                        cx.listener(|this, _, _, cx| {
                            this.open.update(cx, |o, cx| {
                                o.0 = true;
                                cx.notify();
                            });
                        })
                    )
                    .step("↓", "Служба читает базу под этой учётной записью.")
                    .link("idx-svc@EXAMPLE.TEST", Some("учётная запись службы"), true)
            )
            .why("Стрелка есть только у звена, которое открывается: звено без неё читают, а не нажимают"),
        ]
    }

    /// Экран «Вход»: лист по центру, поиск и ключ.
    fn entry_screen(&self, cx: &mut Context<Self>) -> Vec<Demo> {
        vec![
            demo!("Сузить то, что уже на экране", okta_ui::Find::new(&self.find)),
            demo!(
                "Дать сверить ключ посимвольно",
                okta_ui::Key::new("Отпечаток корня", "3f:a1:9c:2e:77:0b")
            ),
            demo!(
                "Впустить в программу: лист входа, окно без рейки и без панели",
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
                            .child(okta_ui::Field::new("Адрес", &self.host).mono(true))
                            .child(okta_ui::Field::new("Учётная запись", &self.user))
                            // Второй вход, а не отказ: окно проходится
                            // целиком на образцах, без машины.
                            .second(Button::new("demo", "Посмотреть на образцах"))
                            .action(Button::new("connect", "Подключиться").primary())
                    )
            )
            .why("Второй вход, а не отказ: окно проходится целиком на образцах, без машины"),
        ]
    }

    /// Экран «Панель»: открывает настоящую панель справа.
    fn panel_screen(&self, cx: &mut Context<Self>) -> Vec<Demo> {
        let open = self.open.read(cx).0;
        vec![
            demo!(
                "Открыть настоящую панель справа — на чтение и на заведение",
                h_flex()
                    .gap(px(7.))
                    .child(
                        Button::new("new-panel", "Завести сервер").on_click(cx.listener(
                            |this, _, _, cx| {
                                this.making.update(cx, |m, cx| {
                                    m.0 = true;
                                    cx.notify();
                                });
                                this.open.update(cx, |o, cx| {
                                    o.0 = true;
                                    cx.notify();
                                });
                            },
                        ))
                    )
                    .child(
                        Button::new("open-panel", if open { "Закрыть панель" } else { "Открыть панель" })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open.update(cx, |o, cx| {
                                    o.0 = !o.0;
                                    cx.notify();
                                });
                            }))
                    )
            )
            .why("Крестик у панели обязателен: панель, которую нельзя закрыть, закрывает собой половину окна навсегда"),
            demo!(
                "Дать прочие действия по трём точкам",
                okta_ui::Menu::new("work-menu")
                    .item("Опросить сейчас", |_, _| {})
                    .line()
                    .danger("Удалить сервер", |_, _| {})
            )
            .why("Разрушительное действие идёт последним и цветом беды"),
            demo!(
                "Дать в меню пункты, у которых одного имени мало",
                okta_ui::Menu::new("work-menu-notes")
                    .item_note("Разрешения", "кому выдан доступ и когда", |_, _| {})
                    .item_note("Настройки", "порты, пути, запуск при входе", |_, _| {})
                    .line()
                    .choice("Светлая половина", true, |_, _| {})
                    .choice("Тёмная половина", false, |_, _| {})
            )
            .why("Подстрока нужна там, куда ходят редко: имя такого раздела человек узнаёт не сразу. Выбор отличается от действия отметкой у нынешнего — он не делает, а переключает"),
            demo!(
                "Сказать сообщение, у которого нет решения",
                Button::new("open-dialog-message", "Диалог: сообщение").on_click(
                    |_, window, cx| {
                        window.open_dialog(cx, move |dialog, _, _| {
                            okta_ui::Dialog::new("copied", "Код скопирован")
                                .says("Код можно вставить в поле подключения — в буфере обмена он уже есть.")
                                .on_close(|_, _, _| {})
                                .apply(dialog)
                        });
                    },
                )
            )
            .why("Подвала у такого диалога нет: решения в нём нет, и кнопка «Хорошо» была бы решением ни о чём"),
            demo!(
                "Спросить подтверждение перед разрушительным",
                Button::new("open-dialog-action", "Диалог: действие").on_click(
                    |_, window, cx| {
                        window.open_dialog(cx, move |dialog, _, _| {
                            okta_ui::Dialog::new("revoke", "Отозвать разрешение?")
                                .says("Доступ отозван для всех, кто им пользуется.")
                                .rows(
                                    Rows::new()
                                        .row(Row::new("Клиент").value("Ноутбук Петрова"))
                                        .row(Row::new("Выдано").value("вчера в 14:32")),
                                )
                                .action(Button::new("revoke-do", "Отозвать").primary())
                                .on_close(|_, _, _| {})
                                .apply(dialog)
                        });
                    },
                )
            )
            .why("Тихая «Отмена» — законный исход рядом с действием, а не сорванное действие. Слово это прибито и своим не заменяется: там, где тихий выход означает не «ничего не делать», а «делать дальше», диалог ящика пока лжёт — предел назван, двери нет. Откройте сначала панель справа, чтобы сравнить её крестик (наш) с крестиком диалога (набора)"),
        ]
    }

    /// Экран «Вопрос»: `Ask`, как он встаёт на раздел — не поверх окна
    /// (закон экрана просит именно всё окно, а витрина держит рейку и
    /// заголовок для навигации по себе же). Показан ДВАЖДЫ нарочно: на всю
    /// ширину раздела, где на развёрнутом окне места обычно хватает, и
    /// следом — в полосе 560 px, где виден сам предел: колонки стороны
    /// жёсткие по 280 (`ask.rs`, `SIDE_COLUMN_WIDTH`), и с полями, зазором
    /// и стрелкой между ними экран просит около 700 px и сжиматься не
    /// умеет. Один первый показ этого предела на развёрнутом окне не
    /// докажет вовсе — второй стоит рядом специально, чтобы владелец увидел
    /// предел, не подгоняя под него размер окна сам.
    fn ask_screen(&self, cx: &mut Context<Self>) -> Vec<Demo> {
        if let Some(allowed) = self.ask_answered {
            return vec![shown(
                "Ответ на заявку дан — так выглядит исход",
                String::from("// исход заявки держит приложение, а не орган"),
                div()
                .size_full()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    v_flex()
                        .items_center()
                        .gap_3()
                        .child(
                            div()
                                .text_size(theme::size::SECTION)
                                .font_weight(theme::weight::HEADING)
                                .child(if allowed { "Разрешено" } else { "Отклонено" }),
                        )
                        .child(Button::new("ask-again", "Задать вопрос снова").on_click(
                            cx.listener(|this, _, _, cx| {
                                this.ask_answered = None;
                                cx.notify();
                            }),
                        )),
                ),
            )];
        }

        // Общее содержимое заявки — своё у каждого показа (`Ask` не
        // `Clone`), но один и тот же текст, чтобы отличался только предел,
        // а не вопрос.
        let ask = |id: &'static str| {
            okta_ui::Ask::new(
                id,
                "Запрашивается разрешение подключиться к агентскому клиенту",
            )
            .side(okta_ui::Side {
                who: Some(okta_ui::Computer::That),
                print: Some("7f3a c91b 44de 0012".into()),
                said_name: Some("Ноутбук Петрова".into()),
                thing: "Агентский клиент".into(),
            })
            .side(okta_ui::Side {
                who: Some(okta_ui::Computer::This),
                // Себя мы не удостоверяем: у нашей колонки отпечатка нет.
                print: None,
                said_name: None,
                thing: "Агенты".into(),
            })
            .toward(okta_ui::Toward::Left)
            // Фраз о правах бывает несколько: одна про то, КАКИЕ права,
            // другая про то, КТО их решает. Слитые в абзац, они читаются
            // одной оговоркой.
            .rights("Сможет читать и запускать агентов на этом компьютере")
            .rights("Что именно ему доступно, решает профиль соединения")
            .deadline("Ответить нужно до 18:00")
            .queued(3)
            // На витрине ответы готовы сразу: часы `ARM` держит приложение,
            // и показывать их тут нечем. Умолчание же — «не готовы»: забыть
            // взвести безопаснее, чем забыть погасить.
            .armed(true)
        };

        vec![
            demo!(
                "Спросить важное во весь раздел: кто, что и чем это грозит",
                div()
                    .w_full()
                    .h(px(480.))
                    .border_1()
                    .border_color(cx.theme().border.opacity(0.6))
                    .rounded(cx.theme().radius)
                    .flex()
                    .child(
                        ask("ask-demo")
                            .on_deny(cx.listener(|this, _, _, cx| {
                                this.ask_answered = Some(false);
                                cx.notify();
                            }))
                            // Закон окна просит жёлтую кнопку у «Разрешить» —
                            // жёлтой её делает накладка палитры зовущего
                            // (`theme::install_with`, см. `main` и кнопку
                            // палитры в шапке), а не сам орган:
                            // `Button::primary()` в ящике тёмный умолчанием.
                            .on_allow(cx.listener(|this, _, _, cx| {
                                this.ask_answered = Some(true);
                                cx.notify();
                            })),
                    )
            )
            .why("Жёлтую кнопку «Разрешить» делает накладка палитры зовущего, а не сам орган: `Button::primary()` в ящике тёмный умолчанием"),
            demo!(
                "Та же заявка в полосе 560 точек — виден предел органа",
                div()
                    .w(px(560.))
                    .h(px(480.))
                    .border_1()
                    .border_color(cx.theme().danger.opacity(0.6))
                    .rounded(cx.theme().radius)
                    .flex()
                    .child(ask("ask-demo-narrow"))
            )
            .why("Колонки стороны жёсткие по 280 (`ask.rs`, `SIDE_COLUMN_WIDTH`): с полями, зазором и стрелкой экран просит около 700 точек и сжиматься не умеет"),
        ]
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
        let over = self.over.read(cx).0;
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
                    // Итоговая подпись под разделом — неподвижна, как и
                    // заголовок: иначе её не видно там, где она нужнее
                    // всего, — на разделе, который не влез.
                    .work_foot(self.foot.clone())
                    .chrome(self.chrome.clone())
                    // Режим «поверх»: рейки нет вовсе (навигация ушла во
                    // вкладки шапки, см. `Chrome`), а панель висит всегда,
                    // даже там, где ей хватило бы места колонкой.
                    .panel_mode(if over { PanelMode::Over } else { PanelMode::Fitted })
                    .when(!over, |shell| shell.rail(self.rail.clone()).rail_width(rail_w))
                    .when(open, |shell| shell.panel(self.panel.clone())),
            )
    }
}

/// Накладка палитры: закон окна просит у «Разрешить» в `Ask` жёлтую кнопку,
/// а `Primary` в ящике тёмный умолчанием (`theme/okta.json`) — жёлтой его
/// делает именно эта накладка, названная приложением через
/// `theme::install_with`, а не правка самого ящика. Называет только
/// `primary.*`: неназванное (`DESIGN.md`, прочие роли) остаётся ящиковым.
/// Витрина решает её одной на всё окно, поэтому и прочие `Button::primary()`
/// здесь становятся того же жёлтого — это цена демонстрации на целом
/// приложении, а не второй, точечный способ красить только `Ask`.
///
/// Цвет текста на жёлтом взят не числом с потолка, а готовыми тёмными
/// токенами той же палитры (`#262120` — наведённый `primary` светлой
/// половины, `#1C1A17` — фон тёмной): свой номер здесь не нужен, он уже
/// есть, и оба сочетания меряны (`contrast.rs`'овской формулой) — 10,4:1 и
/// 11,3:1, запас против требуемых 4,5:1 для текста с лихвой.
const PRIMARY_OVERLAY: &str = r##"{"themes":[
    {"name":"Okta Light","mode":"light","colors":{"primary.background":"#FACC1F","primary.foreground":"#262120"}},
    {"name":"Okta Dark","mode":"dark","colors":{"primary.background":"#FACC1F"}}
]}"##;

fn main() {
    gpui_platform::application()
        .with_assets(gpui_kit_assets::AllAssets)
        .run(|cx: &mut App| {
            gpui_component::init(cx);
            if let Err(e) = okta_ui::theme::install_with(cx, Some(PRIMARY_OVERLAY)) {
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
                // Витрина открывается ШИРИНОЙ С ОКНО, ради которого она и
                // есть: 1c-connect живёт в 680 точках у края экрана. На
                // просторных 1200 любой образец выглядит хорошо и не
                // доказывает ничего — предел находится только на целевой
                // ширине. Растянуть окно по-прежнему можно: это начальный
                // размер, а не потолок.
                window_bounds: Some(gpui::WindowBounds::Windowed(gpui::Bounds::centered(
                    None,
                    size(px(680.), px(860.)),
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
                let panel_name = cx.new(|_| PanelName {
                    title: "Запуск шлюза".into(),
                    renaming: false,
                });
                let panel_name_field =
                    cx.new(|cx| InputState::new(window, cx).default_value("Запуск шлюза"));
                let making = cx.new(|_| PanelNew(false));
                let panel = cx.new(|cx| Side {
                    open: open.clone(),
                    making: making.clone(),
                    name: panel_name,
                    name_field: panel_name_field,
                    new_host: cx.new(|cx| {
                        InputState::new(window, cx).placeholder("srv-02.example.test")
                    }),
                    new_path: cx.new(|cx| {
                        InputState::new(window, cx).placeholder(r"C:\proekty\novy")
                    }),
                    new_secret: cx.new(|cx| {
                        InputState::new(window, cx).default_value("s3cret-password")
                    }),
                    new_port: cx.new(|cx| InputState::new(window, cx).placeholder("8443")),
                    // Нарочно НЕ выбрано: так на витрине видно, что
                    // подсказка отличима от выбранного значения.
                    new_profile: None,
                    new_rod: 0,
                });
                let over = cx.new(|_| OverMode(false));
                // Искомое заводится ДО обоих, кто его читает: и лупа в
                // шапке, и середина смотрят в одну сущность.
                let search = cx.new(|cx| {
                    InputState::new(window, cx).placeholder("Что нужно сделать")
                });
                let work = cx.new(|cx| Work {
                    making: making.clone(),
                    current: current.clone(),
                    open: open.clone(),
                    more_open: false,
                    rod: 0,
                    srv_open: true,
                    kind_open: [true, true],
                    live: [true, false, false],
                    chip_switch: false,
                    chip_switch_open: true,
                    ask_answered: None,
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
                    scope: Some(0),
                    search: search.clone(),
                    secret: cx.new(|cx| {
                        InputState::new(window, cx).default_value("s3cret-password").masked(true)
                    }),
                    secret_hidden: true,
                    empty: cx.new(|cx| InputState::new(window, cx).placeholder("Укажите папку")),
                    long: cx.new(|cx| {
                        InputState::new(window, cx).default_value(
                            r"\\fs03\obmen\proekty\2026\dekabr\otk\chertezhi\korpus-3\reviziya-7",
                        )
                    }),
                });
                let overlay = cx.new(|_| Overlay(true));
                let chrome = cx.new(|_| Bar {
                    current: current.clone(),
                    over: over.clone(),
                    overlay,
                    standard: false,
                    maximize: true,
                    finding: false,
                    find: search.clone(),
                });

                let gallery = cx.new(|cx| Gallery {
                    focus: cx.focus_handle(),
                    focused_once: false,
                    rail,
                    work,
                    head,
                    foot: cx.new(|_| Foot),
                    chrome,
                    panel,
                    open,
                    rail_open,
                    over,
                });
                cx.new(|cx| Root::new(gallery, window, cx))
            })
            .unwrap();
            cx.activate(true);
        });
}

#[cfg(test)]
mod tests {
    /// Склейка чинит разведённое разборщиком и НЕ лезет внутрь кавычек.
    ///
    /// Второе важнее первого: слова экрана разделены настоящими пробелами, и
    /// склейка, съевшая пробел в «Выбрать папку», показала бы зов, который не
    /// собирается.
    #[test]
    fn the_shown_call_is_readable_and_keeps_its_words() {
        assert_eq!(
            super::readable(r#"okta_ui :: Field :: new ("Путь проекта", & self.path).mono (true)"#),
            r#"okta_ui::Field::new("Путь проекта", &self.path).mono(true)"#
        );
    }

    /// Кавычка внутри значения не закрывает его.
    #[test]
    fn an_escaped_quote_does_not_end_the_value() {
        let raw = r#"f ("он сказал \" да \" и ушёл")"#;
        assert_eq!(super::readable(raw), r#"f("он сказал \" да \" и ушёл")"#);
    }
}
