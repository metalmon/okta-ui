//! Проверка раскладки, которую видно и которую можно запустить:
//!
//! ```text
//! cargo run -p okta-ui --example shell
//! ```
//!
//! Каждый слот при отрисовке печатает свой счёт со временем. Что проверяется:
//!
//! - **Наведение курсора на чипы** даёт кадры, и в каждом перерисовывается
//!   середина. Рейка и панель кешированы раскладкой, их счёт должен отставать
//!   в разы. Замер 13 декабря: 72 кадра против 25 у рейки.
//!   Считать кадры можно только на машине, за которой никто не работает:
//!   чужая мышь и переключение окон попадают в тот же счёт.
//! - **Без мыши окно молчит:** пара кадров на запуск и тишина. Счёт, растущий
//!   сам по себе, означает, что кто-то дёргает `notify` на холостом ходу.
//! - **Нажатие на чип** меняет состояние только панели.

use gpui::{
    div, px, size, App, AppContext, Context, Entity, IntoElement, ParentElement, Render,
    SharedString, Styled, Window, WindowOptions,
};
use gpui_component::{
    h_flex,
    sidebar::{Sidebar, SidebarGroup, SidebarMenu, SidebarMenuItem},
    v_flex, ActiveTheme, Icon, Root, TitleBar,
};
use okta_ui::{Block, Chip, IconButton, Mark, Shell};

/// Счёт отрисовок: единственный способ отличить «перерисовалось» от «кажется».
/// Отметка времени нужна затем же: лишние кадры узнаются по шагу между ними.
fn tick(who: &str, n: &mut usize) {
    use std::sync::OnceLock;
    use std::time::Instant;
    static START: OnceLock<Instant> = OnceLock::new();
    let ms = START.get_or_init(Instant::now).elapsed().as_millis();
    *n += 1;
    println!("{ms:>6} {who}: отрисовка {n}");
}

struct Rail {
    draws: usize,
}

impl Render for Rail {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        tick("рейка", &mut self.draws);

        // Группы и значки — из набора; рисовать своё незачем.
        let groups: [(&str, &[(&str, &str)]); 3] = [
            (
                "Состояние",
                &[("Обзор", "icons/activity.svg"), ("Журнал", "icons/list.svg")],
            ),
            (
                "Подсистемы",
                &[
                    ("Сервер", "icons/server.svg"),
                    ("Сетевые папки", "icons/folder.svg"),
                    ("Службы MCP", "icons/plug.svg"),
                    ("Поиск по документам", "icons/search.svg"),
                ],
            ),
            (
                "Обслуживание",
                &[
                    ("Лицензия", "icons/key-round.svg"),
                    ("Резервные копии", "icons/archive.svg"),
                    ("Обновление", "icons/download.svg"),
                ],
            ),
        ];

        Sidebar::new("rail")
            .collapsible(false)
            .footer(
                h_flex()
                    .w_full()
                    .h(px(okta_ui::FOOT_HEIGHT))
                    .px_2()
                    .gap_2()
                    .items_center()
                    .child(Icon::empty().path("icons/server.svg").size(px(14.)))
                    .child(
                        div()
                            .flex_1()
                            .text_size(okta_ui::theme::size::ITEM)
                            .child("backend.srv.example.test"),
                    )
                    .child(
                        Icon::empty()
                            .path("icons/chevron-right.svg")
                            .size(px(14.))
                            .text_color(cx.theme().muted_foreground),
                    ),
            )
            .children(groups.map(|(title, items)| {
                SidebarGroup::new(title).child(SidebarMenu::new().children(
                    items.iter().map(|(name, icon)| {
                        // Кегль пункта рейки равен заголовку чипа: рейка и
                        // середина читаются как одно окно, а не как две
                        // программы рядом. Чертёжные 13,5 заменены по решению
                        // владельца 14 декабря.
                        SidebarMenuItem::new(*name)
                            .icon(Icon::empty().path(*icon))
                            .label_style(gpui::StyleRefinement::default().text_size(okta_ui::theme::size::TITLE))
                            .active(*name == "Сервер")
                    }),
                ))
            }))
    }
}

/// Ряд раздела: слово, знак состояния, пояснение справа.
type Line<'a> = (&'a str, Mark, &'a str);

/// Группа рядов: заголовок (пустой — без заголовка) и сами ряды.
type Group<'a> = (&'a str, &'a [Line<'a>]);

struct Work {
    draws: usize,
    panel: Entity<Panel>,
}

impl Render for Work {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        tick("середина", &mut self.draws);

        let groups: [Group; 3] = [
            (
                "",
                &[
                    ("Расхождения с комплектом", Mark::Warn, "Имя сервера"),
                    ("Службы работают", Mark::Ok, "шлюз на хосте · 5 контейнеров"),
                ],
            ),
            (
                "Сертификаты и доверие",
                &[
                    ("Корень удостоверяющего центра", Mark::Ok, "отпечаток 3f:a1:9c"),
                    ("Сертификаты служб", Mark::Ok, "действительны до 8 января"),
                    ("Сертификаты на местах", Mark::Ok, "разложены шлюзу и бэкенду"),
                    ("Доверие корню на этой машине", Mark::Ok, "установлено"),
                ],
            ),
            (
                "Сеть и доступ",
                &[
                    ("Порт для рабочих мест", Mark::Ok, "443 открыт"),
                    ("Доступ по SSH", Mark::Ok, "22 на хост · им и смотрят машину снаружи"),
                    ("Рабочий стол по RDP", Mark::Ok, "3389 открыт · новое подключение выбрасывает прежнее"),
                    ("Что слушает машина", Mark::Ok, "наружу 443, 3389, 22, 1235 · остальные на петле"),
                ],
            ),
        ];

        v_flex()
            .pb(px(24.))
            .children(groups.into_iter().enumerate().map(|(gi, (title, rows))| {
                let panel = self.panel.clone();
                let mut block = if title.is_empty() {
                    Block::bare()
                } else {
                    Block::new(title).first(gi == 0)
                };
                for (name, mark, note) in rows {
                    let panel = panel.clone();
                    let open: SharedString = (*name).into();
                    block = block.child(
                        Chip::new(*name, *name)
                            .mark(*mark)
                            .note(*note)
                            .chevron(true)
                            .on_click(move |_, _, cx| {
                                panel.update(cx, |panel, cx| {
                                    panel.open = open.clone();
                                    cx.notify();
                                });
                            }),
                    );
                }
                block
            }))
    }
}

struct Panel {
    draws: usize,
    open: SharedString,
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        tick("панель", &mut self.draws);
        let t = cx.theme();
        let kv = |name: &str, value: &str| {
            h_flex()
                .w_full()
                .py(px(5.))
                .gap_3()
                .justify_between()
                .items_baseline()
                .child(
                    div()
                        .text_size(okta_ui::theme::size::KV)
                        .text_color(t.muted_foreground)
                        .child(name.to_string()),
                )
                .child(
                    div()
                        .text_size(okta_ui::theme::size::NOTE)
                        .font_family("JetBrains Mono")
                        .child(value.to_string()),
                )
        };
        let label = |text: &str| {
            div()
                .pt_3()
                .pb_1()
                .text_size(okta_ui::theme::size::LABEL)
                .text_color(t.muted_foreground)
                .child(text.to_string())
        };

        okta_ui::Panel::new(self.open.clone())
            .crumb("служба хоста · srvd.service")
            .menu(
                okta_ui::Menu::new("panel-menu")
                    .item("Опросить сейчас", |_, _| {})
                    .line()
                    .danger("Удалить сервер", |_, _| {}),
            )
            .on_close(|_, _, _| {})
            .on_back(|_, _, _| {})
            .action(okta_ui::Button::new("do", "Запустить").primary().foot())
            .child(label("Состояние"))
            .child(
                h_flex()
                    .gap_2()
                    .items_center()
                    .child(div().size(px(7.)).rounded_full().bg(t.danger))
                    .child(div().child("Не работает")),
            )
            .child(label("Что произошло"))
            .child(
                div()
                    .text_size(okta_ui::theme::size::KV)
                    .child("Машина перезагружена в 03:40. Служба не запустилась, и запускать её после загрузки некому: задача сторожа не заведена."),
            )
            .child(label("Из чего поднята"))
            .child(kv("Размещение", "служба хоста"))
            .child(kv("Юнит", "srvd.service"))
            .child(kv("Слушает", "8443"))
            .child(kv("После перезагрузки", "не запускается"))
    }
}

struct Demo {
    draws: usize,
    head: Entity<Head>,
    chrome: Entity<Chrome>,
    rail: Entity<Rail>,
    work: Entity<Work>,
    panel: Entity<Panel>,
}

impl Render for Demo {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        tick("оболочка", &mut self.draws);
        if self.draws == 1 {
            println!(
                "полотно: {:?}, масштаб экрана: {}",
                window.viewport_size(),
                window.scale_factor()
            );
        }
        // Раскладка получает виды, а не их содержимое: заглянуть внутрь - значит
        // грязниться вместе с ними.
        Shell::new(self.work.clone())
            .work_head(self.head.clone())
            .rail(self.rail.clone())
            .panel(self.panel.clone())
            .chrome(self.chrome.clone())
    }
}

/// Кнопки окна. Слот у раскладки один по роду — вид, а не элемент: иначе
/// правило «слот переживает чужую перерисовку» держится через раз.
/// Заголовок раздела. Неподвижен: прокручивается только перечень под ним.
struct Head;

impl Render for Head {
    fn render(&mut self, _: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .w_full()
            .py_4()
            .justify_between()
            .items_center()
            .child(
                div()
                    .text_size(okta_ui::theme::size::SECTION)
                    .font_weight(okta_ui::theme::weight::HEADING)
                    .child("Сервер"),
            )
            .child(IconButton::bare("refresh", "icons/refresh-cw.svg"))
    }
}

struct Chrome;

impl Render for Chrome {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        // Полоса заголовка своя, из набора: она же тянет окно и держит кнопки.
        TitleBar::new().child(div().text_size(px(13.)).child("Вольт — стенд"))
    }
}

fn main() {
    gpui_platform::application()
        // Значки lucide вшиты в набор: своих рисовать не нужно.
        .with_assets(gpui_kit_assets::AllAssets)
        .run(|cx: &mut App| {
        gpui_component::init(cx);
        // Отказ шрифтов показываем в заголовке окна: консоли у оконной
        // программы нет, а молчать про запасной шрифт нельзя.
        let shrifty = okta_ui::theme::install(cx);
        if let Err(e) = &shrifty {
            println!("{e}");
        }

        let panel = cx.new(|_| Panel {
            draws: 0,
            open: "Запуск шлюза".into(),
        });
        let rail = cx.new(|_| Rail { draws: 0 });
        let chrome = cx.new(|_| Chrome);
        let head = cx.new(|_| Head);
        let work = cx.new(|_| Work {
            draws: 0,
            panel: panel.clone(),
        });

        let options = WindowOptions {
            window_bounds: Some(gpui::WindowBounds::Windowed(gpui::Bounds::centered(
                None,
                size(px(1440.), px(900.)),
                cx,
            ))),
            // Ниже этого окно сжимать нельзя: от работы осталась бы полоса.
            window_min_size: Some(size(px(okta_ui::MIN_WINDOW), px(480.))),
            ..TitleBar::window_options()
        };

        println!(
            "виды: рейка={:?} середина={:?} панель={:?} кнопки={:?}",
            rail.entity_id(),
            work.entity_id(),
            panel.entity_id(),
            chrome.entity_id()
        );

        cx.open_window(options, |window, cx| {
            let demo = cx.new(|_| Demo {
                draws: 0,
                head,
                chrome,
                rail,
                work,
                panel,
            });
            cx.new(|cx| Root::new(demo, window, cx))
        })
        .unwrap();
        cx.activate(true);
    });
}
