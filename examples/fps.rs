//! Измеритель кадров: сколько их выходит и сколько стоит самый дорогой.
//!
//! ```text
//! cargo run -p okta-ui --example fps              # полный раздел
//! cargo run -p okta-ui --example fps -- light     # пустая середина
//! cargo run -p okta-ui --release --example fps    # то же в выпускной сборке
//! ```
//!
//! Зачем отдельно от `shell.rs`: тот считает, **сколько раз** отрисовался
//! каждый вид, и отвечает на вопрос про кеш. Этот считает **время между
//! кадрами** и отвечает на вопрос про плавность. Считать одно по другому
//! нельзя: вид может отрисоваться дважды за кадр и ни разу за десять.
//!
//! Кадры здесь идут подряд: каждый `render` просит следующий
//! (`request_animation_frame`). Это худший случай и он же честный — ровно так
//! окно живёт, пока его тянут за заголовок или пока что-то движется.
//!
//! Числа печатаются и показываются в окне. В окне — чтобы их видел человек,
//! в печать — чтобы их видел прогон.

use gpui::{
    div, px, size, App, AppContext, Context, Entity, IntoElement, ParentElement, Render,
    SharedString, Styled, Window, WindowOptions,
};
use gpui_component::{h_flex, v_flex, ActiveTheme, Root, TitleBar};
use okta_ui::{theme, Block, Chip, Mark, Row, Rows, Shell};
use std::time::Instant;

/// За сколько кадров считаем. Полсекунды на 143 Гц — около семидесяти.
const WINDOW: usize = 120;

struct Meter {
    last: Instant,
    report: Instant,
    dts: Vec<f32>,
    line: SharedString,
    worst: SharedString,
}

impl Meter {
    fn tick(&mut self) {
        let now = Instant::now();
        let dt = now.duration_since(self.last).as_secs_f32() * 1000.;
        self.last = now;
        // Первый кадр после простоя не в счёт: он меряет паузу, а не работу.
        if dt < 500. {
            self.dts.push(dt);
            if self.dts.len() > WINDOW {
                self.dts.remove(0);
            }
        }
        if now.duration_since(self.report).as_secs_f32() < 0.5 || self.dts.len() < 10 {
            return;
        }
        self.report = now;

        let mut sorted = self.dts.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let mid = sorted[sorted.len() / 2];
        let p95 = sorted[sorted.len() * 95 / 100];
        let max = *sorted.last().unwrap();
        self.line = format!("{:.0} к/с · середина {:.2} мс", 1000. / mid, mid).into();
        self.worst = format!("худшие: 95-й {p95:.2} мс · самый {max:.2} мс").into();
        println!("{} · {}", self.line, self.worst);
    }
}

impl Render for Meter {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.tick();
        // Просим следующий кадр: без этого окно рисует и замирает, и мерить
        // нечего.
        window.request_animation_frame();

        h_flex()
            .w_full()
            .py_4()
            .gap_3()
            .items_baseline()
            .child(
                div()
                    .font_family(theme::MONO)
                    .text_size(theme::size::SECTION)
                    .child(self.line.clone()),
            )
            .child(
                div()
                    .font_family(theme::MONO)
                    .text_size(theme::size::NOTE)
                    .text_color(cx.theme().muted_foreground)
                    .child(self.worst.clone()),
            )
    }
}

/// Середина: либо пусто, либо настоящий раздел.
struct Work {
    heavy: bool,
}

impl Render for Work {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.heavy {
            return div().into_any_element();
        }
        let mut block = Block::bare();
        // Пятнадцать чипов — столько в самом длинном разделе чертежа.
        for i in 0..15 {
            let mark = match i % 5 {
                0 => Mark::Ok,
                1 => Mark::Warn,
                2 => Mark::Bad,
                3 => Mark::Busy,
                _ => Mark::Off,
            };
            block = block.child(
                Chip::new(("c", i as usize), format!("Запись номер {i}"))
                    .mark(mark)
                    .note("шлюз на хосте · 5 контейнеров")
                    .chevron(true),
            );
        }
        v_flex()
            .pb(px(24.))
            .child(block)
            .child(
                Rows::new()
                    .row(Row::new("Ядро").value("6.18.38-astra"))
                    .row(Row::new("Свободно").value("57 ГБ"))
                    .row(Row::new("Права администратора").value("есть")),
            )
            .text_color(cx.theme().foreground)
            .into_any_element()
    }
}

struct Rail;

impl Render for Rail {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .bg(cx.theme().sidebar)
            .p_3()
            .gap_2()
            .children((0..8).map(|i| {
                div()
                    .text_size(theme::size::ITEM)
                    .child(format!("Раздел {i}"))
            }))
    }
}

struct Chrome;

impl Render for Chrome {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        TitleBar::new().h(theme::height::TITLE_BAR)
    }
}

struct Stand {
    meter: Entity<Meter>,
    work: Entity<Work>,
    rail: Entity<Rail>,
    chrome: Entity<Chrome>,
}

impl Render for Stand {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Shell::new(self.work.clone())
            .work_head(self.meter.clone())
            .rail(self.rail.clone())
            .chrome(self.chrome.clone())
    }
}

fn main() {
    let heavy = !std::env::args().any(|a| a == "light");
    println!(
        "середина: {}",
        if heavy { "раздел" } else { "пусто" }
    );

    gpui_platform::application()
        .with_assets(gpui_kit_assets::AllAssets)
        .run(move |cx: &mut App| {
            gpui_component::init(cx);
            if let Err(e) = okta_ui::theme::install(cx) {
                println!("{e}");
            }

            let options = WindowOptions {
                window_bounds: Some(gpui::WindowBounds::Windowed(gpui::Bounds::centered(
                    None,
                    size(px(1200.), px(900.)),
                    cx,
                ))),
                ..TitleBar::window_options()
            };

            cx.open_window(options, |window, cx| {
                let now = Instant::now();
                let meter = cx.new(|_| Meter {
                    last: now,
                    report: now,
                    dts: Vec::new(),
                    line: "считаю…".into(),
                    worst: "".into(),
                });
                let work = cx.new(|_| Work { heavy });
                let rail = cx.new(|_| Rail);
                let chrome = cx.new(|_| Chrome);
                let stand = cx.new(|_| Stand {
                    meter,
                    work,
                    rail,
                    chrome,
                });
                cx.new(|cx| Root::new(stand, window, cx))
            })
            .unwrap();
            cx.activate(true);
        });
}
