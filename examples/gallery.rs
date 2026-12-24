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
    input::{Input, InputState},
    select::{Select, SelectState},
    tab::TabBar,
    v_flex, ActiveTheme, Icon, IndexPath, Root, ThemeMode, TitleBar, WindowExt,
};
use okta_ui::{theme, Block, Button, Chip, IconButton, Mark, PanelMode, Row, Rows, Shell};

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
                            "Своя полоса: разворота нет"
                        })
                        .on_click(move |_, _, cx| {
                            me.update(cx, |bar, cx| {
                                bar.standard = !bar.standard;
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
    new_profile: Entity<SelectState<Vec<gpui::SharedString>>>,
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
                        // Список берётся у набора: `okta_ui::Sel` — это ВИД
                        // коробки выбора, а не работающий выбор, и заменить
                        // им `Select` нельзя. Разрыв назван разбором 25.12 и
                        // ждёт своей задачи.
                        .child(okta_ui::Field::holding(
                            "Профиль",
                            Select::new(&self.new_profile),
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
            .into_any_element()
    }
}

/// Подпись над куском: что именно он показывает.
fn label(text: &str, cx: &App) -> impl IntoElement {
    div()
        .pt_4()
        .pb_1()
        .text_size(theme::size::LABEL)
        .text_color(theme::caption(cx))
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
        .text_color(theme::caption(cx))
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
        _ => theme::caption(cx),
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
    scope: Entity<SelectState<Vec<gpui::SharedString>>>,
}

impl Render for Work {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match self.current.read(cx).now {
            Screen::Lists => self.lists(cx).into_any_element(),
            Screen::Progress => progress(cx).into_any_element(),
            Screen::Forms => self.forms(window, cx).into_any_element(),
            Screen::Tree => self.tree_screen(cx).into_any_element(),
            Screen::Entry => self.entry_screen(window, cx).into_any_element(),
            Screen::Panel => self.panel_screen(cx).into_any_element(),
            Screen::Ask => self.ask_screen(cx).into_any_element(),
        }
    }
}

impl Work {
    /// Экран «Перечни»: чип во всех состояниях, группа, плотные строки.
    fn lists(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let switch_on = self.chip_switch;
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
            .child(label("Чип: свич — положение ставит вызывающий, чип только рисует", cx))
            .child(
                Block::bare().child(
                    Chip::new("c-switch", "Автозапуск агента")
                        .note(if switch_on { "включён" } else { "выключен" })
                        .switch(switch_on)
                        .on_switch(cx.listener(|this, on: &bool, _, cx| {
                            this.chip_switch = *on;
                            cx.notify();
                        })),
                ),
            )
            .child(label(
                "Чип: свич и нажатие вместе — стрелки нет, место справа занял свич",
                cx,
            ))
            .child(
                Block::bare().child({
                    let open = self.open.clone();
                    let open_now = self.open.read(cx).0;
                    Chip::new("c-switch-open", "Бухгалтерия")
                        .note(if open_now {
                            "панель открыта справа"
                        } else {
                            "нажмите строку — откроется панель"
                        })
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
                }),
            )
            .child(label("Плотные строки: их читают, а не нажимают", cx))
            .child(
                Rows::new()
                    .row(Row::new("Ядро").value("6.18.38-astra"))
                    .row(Row::new("Свободно").value("57 ГБ"))
                    .row(Row::new("Права администратора").value("есть"))
                    .row(Row::new("Комплект").value("C:\\dev\\example-app\\target\\debug").wrap(true))
                    .row(
                        Row::new("Примечание")
                            .value(
                                "Значение здесь — обычная проза с переносом по словам, а не \
                                 путь и не число: моноширинный ей не идёт.",
                            )
                            .prose(true),
                    ),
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
                            this.text_color(theme::caption(cx))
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
                            .when(done, |this| this.text_color(theme::caption(cx)))
                            .child(title.to_string()),
                    )
                    .child(
                        div()
                            .text_size(theme::size::NOTE)
                            .text_color(theme::caption(cx))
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
                    .text_color(theme::caption(cx))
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
                    .text_color(theme::caption(cx))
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
                    .when(!loud, |this| this.text_color(theme::caption(cx)))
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
                .child(log_line("16:51:01", "·", "паспорт машины снят", theme::caption(cx)))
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
            // Поле — ОРГАН (`okta_ui::Field`), а не сборка из подписи и
            // ввода руками. Пока витрина собирала его своими `label`/`field`,
            // каждый, кто смотрел сюда как на образец, переписывал их у себя
            // — так и вышло у окна 1c-connect.
            .child(div().pt_4().child(
                // Кнопка у поля СЛИТНАЯ и со значком: это первая из двух
                // законных форм. Прежде здесь стояла третья — кнопка со
                // словом через зазор, — которой закон окна не знает.
                okta_ui::Field::new("Путь рабочего места", &self.cred)
                    .mono(true)
                    .pick(okta_ui::Pick::File),
            ))
            .child(div().pt_4().child(
                okta_ui::Field::new("Путь на машине", &self.mount).mono(true),
            ))
            // Вторая законная форма: кнопка во всю ширину отдельной строкой.
            .child(div().pt_4().child(
                Button::new("check-path", "Проверить путь").full(),
            ))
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
                            .text_color(theme::caption(cx))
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
        let kind_open = self.kind_open;
        let live = self.live;
        v_flex()
            .pb(px(24.))
            .child(label(
                "Соединения деревом: род — узел, соединение — лист. Отметка и свич на листе",
                cx,
            ))
            .child(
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
                    ),
            )
            .child(label("Дерево: узел раскрывается, лист открывает панель", cx))
            .child(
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
                            .on_toggle(|_, _, _| {}),
                    ),
            )
            .child(label("Цепочка доступа: кто это увидит", cx))
            .child(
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
                    .text_color(theme::caption(cx))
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
            // Второй вид панели: форма ЗАВЕДЕНИЯ. Без него витрина
            // показывала только чтение, и `Panel::second` с полями ввода не
            // нашёл бы никто — владелец спросил об этом первым делом.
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
                )),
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
            .child(label(
                "Диалог: обычный, поверх приглушённого окна — откройте сначала панель \
                 справа (кнопка выше), чтобы сравнить её крестик (наш `icons/x.svg`) с \
                 крестиком диалога (набора) и увидеть приглушение на настоящем \
                 содержимом, а не на пустом поле",
                cx,
            ))
            .child(
                h_flex()
                    .gap(px(7.))
                    .child(
                        // Сообщение без действия: подвала у него нет, и
                        // закрывают его крестиком набора (чужим, не нашим
                        // `icons/x.svg` у `Panel`) или щелчком мимо.
                        Button::new("open-dialog-message", "Диалог: сообщение").on_click(
                            |_, window, cx| {
                                window.open_dialog(cx, move |dialog, _, _| {
                                    okta_ui::Dialog::new("copied", "Код скопирован")
                                        .says(
                                            "Код можно вставить в поле подключения — в буфере \
                                             обмена он уже есть.",
                                        )
                                        .on_close(|_, _, _| {})
                                        .apply(dialog)
                                });
                            },
                        ),
                    )
                    .child(
                        // С действием: подвал приходит вместе с ним, и тихая
                        // «Отмена» — законный исход рядом, а не сорванное
                        // действие.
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
                        ),
                    ),
            )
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
    fn ask_screen(&self, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(allowed) = self.ask_answered {
            return div()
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
                )
                .into_any_element();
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
                print: "7f3a c91b 44de 0012".into(),
                said_name: Some("Ноутбук Петрова".into()),
                thing: "Агентский клиент".into(),
            })
            .side(okta_ui::Side {
                who: Some(okta_ui::Computer::This),
                print: "0000 1111 2222 3333".into(),
                said_name: None,
                thing: "Агенты".into(),
            })
            .toward(okta_ui::Toward::Left)
            .rights("Сможет читать и запускать агентов на этом компьютере")
            .deadline("Ответить нужно до 18:00")
            .queued(1)
        };

        v_flex()
            .pb(px(24.))
            .gap_3()
            .child(label(
                "На всю ширину раздела — обычно места хватает, колонки не теснятся",
                cx,
            ))
            .child(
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
                    ),
            )
            .child(label(
                "Та же заявка в полосе 560 px: колонки по 280 не сжимаются и уходят за край",
                cx,
            ))
            .child(
                div()
                    .w(px(560.))
                    .h(px(480.))
                    .border_1()
                    .border_color(cx.theme().danger.opacity(0.6))
                    .rounded(cx.theme().radius)
                    .flex()
                    .child(ask("ask-demo-narrow")),
            )
            .into_any_element()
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
                    new_profile: cx.new(|cx| {
                        SelectState::new(
                            vec![
                                gpui::SharedString::from("Разработчик"),
                                gpui::SharedString::from("Бизнес-пользователь"),
                            ],
                            Some(IndexPath::new(0)),
                            window,
                            cx,
                        )
                    }),
                    new_rod: 0,
                });
                let over = cx.new(|_| OverMode(false));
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
                let overlay = cx.new(|_| Overlay(true));
                let chrome = cx.new(|cx| Bar {
                    current: current.clone(),
                    over: over.clone(),
                    overlay,
                    standard: false,
                    finding: false,
                    find: cx.new(|cx| {
                        InputState::new(window, cx).placeholder("Поиск по разделу")
                    }),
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
                    over,
                });
                cx.new(|cx| Root::new(gallery, window, cx))
            })
            .unwrap();
            cx.activate(true);
        });
}
