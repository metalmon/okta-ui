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
use gpui_component::{h_flex, v_flex, ActiveTheme, Root};
use okta_ui::{Chip, Mark, Shell};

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
        v_flex()
            .p_3()
            .gap_1()
            .child(
                div()
                    .text_color(cx.theme().muted_foreground)
                    .child("Разделы"),
            )
            .children(["Обзор", "Сервер", "Сетевые папки"].map(|name| div().py_1().child(name)))
    }
}

struct Work {
    draws: usize,
    panel: Entity<Panel>,
}

impl Render for Work {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        tick("середина", &mut self.draws);

        let rows = [
            ("Службы работают", Mark::Ok, "шлюз на хосте · 5 контейнеров"),
            ("Расхождения с комплектом", Mark::Warn, "Имя сервера"),
            ("Запуск шлюза", Mark::Bad, "не отвечает на 8443"),
            ("Сторож после перезагрузки", Mark::Off, "только для Linux"),
        ];

        v_flex()
            .p_4()
            .gap_2()
            .children(rows.map(|(title, mark, note)| {
                let panel = self.panel.clone();
                let open: SharedString = title.into();
                Chip::new(title, title)
                    .mark(mark)
                    .note(note)
                    .chevron(true)
                    .on_click(move |_, _, cx| {
                        // Пачкается одна сущность — панель. Рейку и середину
                        // это не касается, что и показывает счёт в консоли.
                        panel.update(cx, |panel, cx| {
                            panel.open = open.clone();
                            cx.notify();
                        });
                    })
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
        v_flex()
            .p_4()
            .gap_2()
            .child(div().text_size(px(17.)).child(self.open.clone()))
            .child(
                div()
                    .text_color(cx.theme().muted_foreground)
                    .child("состояние · что произошло · что произойдёт"),
            )
    }
}

struct Demo {
    draws: usize,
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
            .rail(self.rail.clone())
            .panel(self.panel.clone())
            .chrome(self.chrome.clone())
    }
}

/// Кнопки окна. Слот у раскладки один по роду — вид, а не элемент: иначе
/// правило «слот переживает чужую перерисовку» держится через раз.
struct Chrome;

impl Render for Chrome {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        h_flex().h(px(46.)).px_3().justify_end().child("— □ ✕")
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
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
            ..Default::default()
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
