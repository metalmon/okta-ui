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

use gpui::{
    div, prelude::FluentBuilder, px, size, App, AppContext, Context, Entity, InteractiveElement,
    IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, Window, WindowOptions,
};
use gpui_component::{
    h_flex,
    sidebar::{Sidebar, SidebarGroup, SidebarMenu, SidebarMenuItem},
    collapsible::Collapsible,
    v_flex, ActiveTheme, Icon, Root, Sizable, TitleBar,
};
use okta_ui::{theme, Block, Chip, IconButton, Mark, Row, Rows, Shell};

/// Путь ключа в образце формы: в окне он с рабочего места, значит виндовый.
const KEYTAB: &str = r"C:\srv\proekty.cred";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Lists,
    Progress,
    Forms,
    Panel,
}

impl Screen {
    fn all() -> [(Screen, &'static str, &'static str); 4] {
        [
            (Screen::Lists, "Перечни", "icons/list.svg"),
            (Screen::Progress, "Ход работы", "icons/activity.svg"),
            (Screen::Forms, "Формы", "icons/square-pen.svg"),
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
    screen: Entity<Current>,
    rail: Entity<Rail>,
    work: Entity<Work>,
    head: Entity<Head>,
    chrome: Entity<Chrome>,
}

/// Какой экран открыт. Отдельной сущностью: её читают и рейка, и середина.
struct Current(Screen);

struct Rail {
    current: Entity<Current>,
}

impl Render for Rail {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let now = self.current.read(cx).0;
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
                    .child(div().flex_1().text_size(theme::size::TITLE).child("галерея")),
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
                                    c.0 = screen;
                                    cx.notify();
                                });
                            })
                    }),
                )),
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
                    .child(self.current.read(cx).0.title()),
            )
            .child(IconButton::bare("refresh", "icons/refresh-cw.svg"))
    }
}

struct Chrome;

impl Render for Chrome {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        TitleBar::new().child(div().text_size(px(13.)).child("Галерея органов"))
    }
}

struct Work {
    current: Entity<Current>,
    /// Раскрыто ли «Дополнительно». Открытость держит вызывающий: органы
    /// набора управляемые, своего состояния у них нет.
    more_open: bool,
}

impl Work {
    /// Подпись над образцом: что именно показывает этот кусок.
    fn label(text: &str, cx: &App) -> impl IntoElement {
        div()
            .pt_4()
            .pb_1()
            .text_size(theme::size::LABEL)
            .text_color(cx.theme().muted_foreground)
            .child(text.to_string())
    }
}

impl Render for Work {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match self.current.read(cx).0 {
            Screen::Lists => lists(cx).into_any_element(),
            Screen::Progress => progress(cx).into_any_element(),
            Screen::Forms => self.forms(cx).into_any_element(),
            Screen::Panel => v_flex()
                .pt_4()
                .child(
                    div()
                        .text_size(theme::size::KV)
                        .text_color(cx.theme().muted_foreground)
                        .child("Панель показана справа, а не здесь."),
                )
                .into_any_element(),
        }
    }
}

/// Экран «Перечни»: чип во всех состояниях, группа, плотные строки.
fn lists(cx: &App) -> impl IntoElement {
    let t = cx.theme();
    v_flex()
        .pb(px(24.))
        .child(Work::label("Чип: отметки", cx))
        .child(
            Block::bare()
                .child(Chip::new("c1", "Сделано").mark(Mark::Ok).note("шлюз на хосте · 5 контейнеров").chevron(true))
                .child(Chip::new("c2", "Разошлось").mark(Mark::Warn).note("было volt-01, стало srv.example.test").chevron(true))
                .child(Chip::new("c3", "Сломано").mark(Mark::Bad).note("не отвечает на 8443").chevron(true))
                .child(Chip::new("c4", "Идёт работа").mark(Mark::Busy).note("загружено 3 образа из 5").chevron(true))
                .child(Chip::new("c5", "Неприменимо").mark(Mark::Off).note("только для машины с Linux").chevron(true)),
        )
        .child(Work::label("Чип: без отметки, без стрелки, выбранный", cx))
        .child(
            Block::bare()
                .child(Chip::new("c6", "Запись без отметки").note("перечисление, а не приговор").chevron(true))
                .child(Chip::new("c7", "Без стрелки").mark(Mark::Ok).note("панели у этой записи нет"))
                .child(Chip::new("c8", "Выбранный").mark(Mark::Ok).note("его панель открыта справа").chevron(true).current(true)),
        )
        .child(Work::label("Плотные строки: их читают, а не нажимают", cx))
        .child(
            Rows::new()
                .row(Row::new("Ядро").value("6.18.38-astra"))
                .row(Row::new("Свободно").value("57 ГБ"))
                .row(Row::new("Права администратора").value("есть"))
                .row(Row::new("Комплект").value("C:\\dev\\volt-setup\\target\\debug").wrap(true)),
        )
        .child(Work::label("Состояние: точка и слово", cx))
        .child(
            v_flex()
                .gap_2()
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(div().size(px(7.)).rounded_full().bg(t.success))
                        .child(div().text_size(theme::size::TITLE).child("Работает")),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(div().size(px(7.)).rounded_full().bg(t.danger))
                        .child(div().text_size(theme::size::TITLE).child("Не работает")),
                )
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(div().size(px(7.)).rounded_full().bg(t.muted_foreground))
                        .child(div().text_size(theme::size::TITLE).child("Не проверялось")),
                ),
        )
}


/// Экран «Ход работы»: шаги обряда, полосы, журнал, тревога и замечание.
fn progress(cx: &App) -> impl IntoElement {
    let t = cx.theme();
    // Кружков с заливкой нет: цветовые пятна не в строе этого окна. Номер
    // шага приглушённым, сделанный — той же галочкой, что в отметке чипа,
    // идущий — тёмным и насыщеннее. Отступление от чертежа, решение
    // владельца 14 декабря.
    let step = |n: &str, title: &str, note: &str, done: bool, now: bool| {
        h_flex()
            .w_full()
            .gap(px(13.))
            .py(px(13.))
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
                                .child(Icon::empty().path("icons/check.svg").size(px(14.)))
                        } else if now {
                            this.text_color(t.foreground)
                                .font_weight(theme::weight::NAME)
                                .child(n.to_string())
                        } else {
                            this.text_color(t.muted_foreground).child(n.to_string())
                        }
                    }),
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
                            .child(title.to_string()),
                    )
                    .child(
                        div()
                            .text_size(theme::size::NOTE)
                            .text_color(t.muted_foreground)
                            .child(note.to_string()),
                    ),
            )
    };
    let bar = |share: f32| {
        div()
            .w_full()
            // Тоньше чертёжных шести: сплошная заливка в шесть пикселей
            // читается грубо и перебивает собой строки вокруг.
            .h(px(4.))
            .rounded(px(2.))
            .bg(t.muted)
            .overflow_hidden()
            .child(
                div()
                    .h_full()
                    .w(gpui::relative(share))
                    .rounded(px(2.))
                    .bg(t.foreground.opacity(0.7)),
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

    v_flex()
        .pb(px(24.))
        .child(Work::label("Шаги обряда: сделано, идёт, впереди", cx))
        .child(
            v_flex()
                .child(step("1", "Паспорт машины", "ядро 6.18.38 · 57 ГБ свободно", true, false))
                .child(step("2", "Загрузка образов", "3 из 5 · volt-backend", false, true))
                .child(step("3", "Корень удостоверяющего центра", "ждёт", false, false)),
        )
        .child(Work::label("Полоса хода: доля сделанного", cx))
        .child(v_flex().gap_3().child(bar(0.62)).child(bar(1.0)))
        .child(Work::label("Журнал: время, отметка, строка", cx))
        .child(
            v_flex()
                .child(log_line("16:51:01", "·", "паспорт машины снят", t.muted_foreground))
                .child(log_line("16:51:04", "+", "образы загружены", t.success))
                .child(log_line("16:51:09", "!", "комплекта нет: укажите --kit", t.danger)),
        )
        .child(Work::label("Замечание и тревога", cx))
        .child(
            v_flex()
                .gap_3()
                .child(
                    h_flex()
                        .w_full()
                        .gap_2()
                        .items_start()
                        .child(
                            div()
                                .w(px(10.))
                                .flex_shrink_0()
                                .text_color(t.warning)
                                .font_family("JetBrains Mono")
                                .child("!"),
                        )
                        .child(
                            div()
                                .flex_1()
                                .text_size(theme::size::NOTE)
                                .text_color(t.muted_foreground)
                                .child("Имя папки занято. Подпись взята по родительской папке; внутри службы она должна быть своя."),
                        ),
                )
                .child(
                    h_flex()
                        .w_full()
                        .gap_2()
                        .items_start()
                        .p_3()
                        .rounded(t.radius)
                        .bg(t.danger.opacity(0.07))
                        .child(
                            div()
                                .w(px(10.))
                                .flex_shrink_0()
                                .text_color(t.danger)
                                .font_family("JetBrains Mono")
                                .child("!"),
                        )
                        .child(
                            div()
                                .flex_1()
                                .text_size(theme::size::NOTE)
                                .child("Права сотрудника на документ не проверяются. Спросивший получит ответ из любого документа этой службы."),
                        ),
                ),
        )
}

impl Work {

/// Экран «Формы»: поля, выбор, переключатель рода, свёрнутое, файл.
fn forms(&self, cx: &mut Context<Self>) -> impl IntoElement {
    let t = cx.theme();
    let open = self.more_open;
    let field = |value: &str, mono: bool| {
        div()
            .flex_1()
            .h(px(33.))
            .px(px(10.))
            .rounded(t.radius)
            .border_1()
            .border_color(t.border)
            .bg(t.popover)
            .flex()
            .items_center()
            .when(mono, |this| this.font_family("JetBrains Mono"))
            .text_size(theme::size::ITEM)
            .child(value.to_string())
    };
    let seg = |left: &str, right: &str| {
        h_flex()
            .p(px(3.))
            .gap(px(3.))
            .rounded(t.radius)
            .bg(t.muted)
            .child(
                div()
                    .h(px(27.))
                    .px(px(11.))
                    .rounded(px(3.))
                    .bg(t.popover)
                    .flex()
                    .items_center()
                    .text_size(theme::size::ITEM)
                    .font_weight(theme::weight::NAME)
                    .child(left.to_string()),
            )
            .child(
                div()
                    .h(px(27.))
                    .px(px(11.))
                    .flex()
                    .items_center()
                    .text_size(theme::size::ITEM)
                    .text_color(t.muted_foreground)
                    .child(right.to_string()),
            )
    };

    v_flex()
        .pb(px(24.))
        .child(Work::label("Поле с кнопкой выбора — путь рабочего места", cx))
        .child(
            h_flex()
                .w_full()
                .gap(px(7.))
                .child(field(KEYTAB, true))
                .child(okta_ui::Button::new("pick", "Выбрать…")),
        )
        .child(Work::label("Поле без кнопки — путь на машине", cx))
        .child(h_flex().w_full().child(field("/mnt/proekty", true)))
        .child(Work::label("Переключатель рода", cx))
        .child(seg("Билет Kerberos", "Пароль"))
        .child(Work::label("Выбор из списка", cx))
        .child(
            h_flex()
                .w_full()
                .h(px(33.))
                .px(px(10.))
                .rounded(t.radius)
                .border_1()
                .border_color(t.border)
                .bg(t.background)
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(theme::size::ITEM)
                        .child("По файловым серверам"),
                )
                .child(Icon::empty().path("icons/chevron-down.svg").size(px(15.))),
        )
        .child(Work::label("Файл: путь, который показывают, а не правят", cx))
        .child(
            h_flex()
                .w_full()
                .gap(px(10.))
                .items_center()
                .p(px(9.))
                .rounded(t.radius_lg)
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
        .child(Work::label("Дополнительно: раскрывается по-настоящему", cx))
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
                        .border_t_1()
                        .border_color(t.border.opacity(0.6))
                        .text_color(t.muted_foreground)
                        .hover(|s| s.text_color(t.foreground))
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
                    v_flex()
                        .gap_2()
                        .pb_2()
                        .child(
                            div()
                                .text_size(theme::size::LABEL)
                                .text_color(t.muted_foreground)
                                .child("Версия SMB"),
                        )
                        .child(field("3.1.1 — по умолчанию", false))
                        .child(
                            div()
                                .text_size(theme::size::LABEL)
                                .text_color(t.muted_foreground)
                                .child("Кодировка имён"),
                        )
                        .child(field("utf8 — по умолчанию", false)),
                ),
        )
}

}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Shell::new(self.work.clone())
            .work_head(self.head.clone())
            .rail(self.rail.clone())
            .chrome(self.chrome.clone())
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

            let current = cx.new(|_| Current(Screen::Lists));
            let rail = cx.new(|_| Rail {
                current: current.clone(),
            });
            let head = cx.new(|_| Head {
                current: current.clone(),
            });
            let work = cx.new(|_| Work {
                current: current.clone(),
                more_open: false,
            });
            let chrome = cx.new(|_| Chrome);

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
                let gallery = cx.new(|_| Gallery {
                    screen: current,
                    rail,
                    work,
                    head,
                    chrome,
                });
                cx.new(|cx| Root::new(gallery, window, cx))
            })
            .unwrap();
            cx.activate(true);
        });
}
