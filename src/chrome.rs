//! Полоса заголовка: своё содержимое слева, зазор для перетаскивания и
//! кнопки окна справа.
//!
//! **Полоса бывает своя и стандартная, и это выбор зовущего**
//! ([`Chrome::standard`]). Умолчание — своя.
//!
//! *Зачем своя.* Полоса набора (`gpui_component::TitleBar`) спрашивает про
//! кнопки ПЛАТФОРМУ, а не приложение: `Window::window_controls()` — это «что
//! умеет система», и на Windows `maximize` там всегда `true`. Это не
//! недосмотр набора, а умолчание самого gpui: `window_controls()` в
//! windows-слое не переопределён вовсе, и работает ответ трейта «умею всё»
//! (`platform.rs`: «Assume that we can do anything, unless told otherwise»).
//! Выключателя наружу `TitleBar` не даёт — её `WindowControls` закрыт, из
//! настроек только `on_close_window`. Окно, которому разворот на весь экран
//! не положен (растянутое на широкий экран, оно рвёт строку и оставляет
//! пустое поле), погасить его не может ничем. Наша полоса берёт это выбором:
//! [`Chrome::maximize`] и [`Chrome::minimize`] — слово приложения, а ответ
//! платформы остаётся запретом сверху, не приказом.
//!
//! *Зачем стандартная.* Она ведёт себя как полоса любого другого окна и
//! тащит окно двумя путями сразу — областью `Drag` и своим отслеживанием
//! мыши (`start_window_move`). Кому все три кнопки положены, тому и брать
//! чужое незачем.
//!
//! *Что нельзя сложить.* Стандартная + `maximize(false)` — противоречие:
//! набор разворот не гасит, и просьба молча пропала бы. В отладке это
//! паника с объяснением, а не тихое «почти так».
//!
//! **Высоту полосы держит [`Shell`](crate::Shell), а не она сама.** Орган
//! растянут на `h_full` по коробке, которую ему дали: иначе у одного факта
//! два носителя, и завтра они разойдутся молча. Кто ставит полосу без
//! `Shell`, задаёт высоту сам (`theme::height::TITLE_BAR`).
//!
//! **Перетаскивание — только у зазора.** Между содержимым и кнопками окна
//! стоит один растянутый `div` с `window_control_area(Drag)`; на Windows это
//! `WM_NCHITTEST` → `HTCAPTION`, готовый приём системы, а не самодельное
//! отслеживание мыши. Вся полоса областью перетаскивания НЕ становится: иначе
//! каждый орган в ней обязан гасить нажатие у себя, а забывший — уводит окно
//! вместо дела. Соседи в `flex` лежат непересекающимися прямоугольниками, и
//! защищать там нечего по устройству.
//!
//! **На Windows нажатие по кнопке окна решает сама система.** У кнопки без
//! своего действия обработчика нет вовсе — есть `window_control_area`, и
//! оттуда приходят и подсветка раскладок при наведении на разворот, и верная
//! отрисовка. Свой обработчик это отнял бы. На прочих платформах то же
//! действие зовётся напрямую (`minimize_window`, `zoom_window`,
//! `remove_window`).

#[cfg(target_os = "linux")]
use gpui::Decorations;
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, ElementId, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window,
    WindowControlArea,
};
use gpui_component::{h_flex, ActiveTheme};

/// Кнопка окна: что рисуем, что делаем и за какую область отвечает система.
#[derive(Clone, Copy)]
enum Control {
    Minimize,
    Maximize,
    Restore,
    Close,
}

impl Control {
    fn id(self) -> &'static str {
        match self {
            Self::Minimize => "minimize",
            Self::Maximize => "maximize",
            Self::Restore => "restore",
            Self::Close => "close",
        }
    }

    fn icon(self) -> &'static str {
        match self {
            Self::Minimize => "icons/window-minimize.svg",
            Self::Maximize => "icons/window-maximize.svg",
            Self::Restore => "icons/window-restore.svg",
            Self::Close => "icons/window-close.svg",
        }
    }

    fn area(self) -> WindowControlArea {
        match self {
            Self::Minimize => WindowControlArea::Min,
            Self::Maximize | Self::Restore => WindowControlArea::Max,
            Self::Close => WindowControlArea::Close,
        }
    }

    /// Что делает кнопка там, где система её не берёт на себя.
    fn act(self, window: &mut Window) {
        match self {
            Self::Minimize => window.minimize_window(),
            Self::Maximize | Self::Restore => window.zoom_window(),
            Self::Close => window.remove_window(),
        }
    }
}

/// Кнопка окна — блок во всю высоту полосы, а не кнопка со скруглением.
///
/// Так они устроены в полосе любого окна: подсветка берёт весь блок до
/// верхнего и нижнего края, а у крестика она красная. Это не украшение —
/// крестик стоит в углу, куда мышь приводят броском, и красный блок говорит,
/// что бросок попал именно в него, а не в соседа.
///
/// `own` — действие зовущего вместо обычного (крестик, который не закрывает,
/// а прячет в трей, — не редкость).
fn control(
    kind: Control,
    own: Option<crate::Handler>,
    tip: Option<SharedString>,
    cx: &App,
) -> impl IntoElement {
    let t = cx.theme();
    let (hover_bg, hover_fg, active_bg) = if matches!(kind, Control::Close) {
        (t.danger, t.danger_foreground, t.danger_active)
    } else {
        (t.secondary_hover, t.secondary_foreground, t.secondary_active)
    };
    // Системе кнопку отдаём только тогда, когда своего действия у неё нет:
    // `window_control_area` на Windows значит «щелчок сюда — не мой», и
    // обработчик зовущего до неё бы не дошёл.
    let to_system = own.is_none() && cfg!(target_os = "windows");

    div()
        .id(kind.id())
        .flex()
        .justify_center()
        .items_center()
        // Квадрат по высоте полосы — тот же приём, что у набора.
        .w(crate::theme::height::TITLE_BAR)
        .h_full()
        .flex_shrink_0()
        .text_color(t.foreground)
        .hover(|style| style.bg(hover_bg).text_color(hover_fg))
        .active(|style| style.bg(active_bg).text_color(hover_fg))
        .when_some(tip, |this, text| {
            this.tooltip(move |window, cx| {
                gpui_component::tooltip::Tooltip::new(text.clone()).build(window, cx)
            })
        })
        .when(to_system, |this| this.window_control_area(kind.area()))
        .when(!to_system, |this| {
            this.on_click(move |event, window, cx| match &own {
                Some(handler) => handler(event, window, cx),
                None => kind.act(window),
            })
        })
        .child(
            gpui_component::Icon::empty()
                .path(kind.icon())
                .size(crate::theme::height::GLYPH),
        )
}

#[derive(IntoElement)]
pub struct Chrome {
    id: ElementId,
    children: Vec<AnyElement>,
    standard: bool,
    minimize: bool,
    maximize: bool,
    on_close: Option<crate::Handler>,
    close_tip: Option<SharedString>,
}

impl Chrome {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            children: Vec::new(),
            standard: false,
            minimize: true,
            maximize: true,
            on_close: None,
            close_tip: None,
        }
    }

    /// Брать полосу набора (`gpui_component::TitleBar`) вместо своей.
    ///
    /// Кнопки окна тогда её, и какие из них рисовать — решает платформа:
    /// [`Chrome::maximize`] и [`Chrome::minimize`] в этом случае не значат
    /// ничего. Просьбу погасить разворот вместе со стандартной полосой ящик
    /// в отладке роняет паникой: молча пропавшая просьба хуже отказа.
    pub fn standard(mut self, borrowed: bool) -> Self {
        self.standard = borrowed;
        self
    }

    /// Рисовать ли «свернуть».
    pub fn minimize(mut self, draw: bool) -> Self {
        self.minimize = draw;
        self
    }

    /// Рисовать ли «развернуть на весь экран».
    ///
    /// Окну с выверенной раскладкой разворот часто не положен: растянутое на
    /// широкий экран, оно рвёт строку и оставляет пустое поле. Набор такого
    /// выбора не даёт — см. докстроку ящика.
    pub fn maximize(mut self, draw: bool) -> Self {
        self.maximize = draw;
        self
    }

    /// Что делает крестик. Без этого он закрывает окно
    /// (`Window::remove_window`).
    pub fn on_close(
        mut self,
        handler: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(std::rc::Rc::new(handler));
        self
    }

    /// Подпись крестика, когда он делает не то, что обещает слово «закрыть».
    pub fn close_tip(mut self, text: impl Into<SharedString>) -> Self {
        self.close_tip = Some(text.into());
        self
    }
}

impl ParentElement for Chrome {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Chrome {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // Подсказка крестика без действия лжёт о том, что он делает:
        // «Скрыть в трей» на кнопке, которая зовёт `remove_window`.
        debug_assert!(
            self.close_tip.is_none() || self.on_close.is_some(),
            "задана подпись крестика, но не задано его действие: подсказка обещает одно, а крестик сделает другое"
        );
        // У полосы НАБОРА своё действие крестика работает только на Linux
        // (её `on_close_window` сам это объявляет), а на Windows и macOS
        // кнопку держит система. Молча потерянная просьба хуже отказа — тем
        // же доводом, что у погашенного разворота строкой ниже.
        debug_assert!(
            !self.standard || self.on_close.is_none(),
            "полоса набора не умеет чужого действия крестика нигде, кроме Linux: либо своя полоса (`standard(false)`), либо крестик системы"
        );
        if self.standard {
            debug_assert!(
                self.maximize && self.minimize,
                "полоса набора не даёт выбирать кнопки окна: она спрашивает платформу, а та на Windows всегда отвечает «умею». Либо своя полоса (`standard(false)`), либо все кнопки"
            );
            let mut bar = gpui_component::TitleBar::new();
            if let Some(handler) = self.on_close {
                // `on_close_window` у набора действует только на Linux — там
                // крестик рисует он сам. На Windows и macOS кнопку окна
                // держит система, и чужое действие ей не передать.
                bar = bar.on_close_window(move |event, window, cx| handler(event, window, cx));
            }
            return bar.children(self.children).into_any_element();
        }

        h_flex()
            .id(self.id)
            .w_full()
            // Высота — от коробки, которую дал `Shell`. См. докстроку модуля.
            .h_full()
            // Дети тянутся во всю высоту полосы, а не жмутся к её середине.
            // `items_center` тут стоил двух бед разом: зазор перетаскивания —
            // коробка без содержимого — получал НУЛЕВУЮ высоту, и таскать
            // окно было не за что вовсе; а вкладки переставали доставать до
            // краёв полосы, и подложка их блока висела посередине. Кому
            // середина нужна (кнопки), тот центрует себя сам.
            .items_stretch()
            .pl(crate::theme::space::EDGE)
            .children(self.children)
            .child(
                div()
                    .flex_1()
                    // Высота обязательна: область перетаскивания — это
                    // прямоугольник попадания, а не пустое место в
                    // раскладке.
                    .h_full()
                    .window_control_area(WindowControlArea::Drag),
            )
            .children(controls(
                window,
                cx,
                self.minimize,
                self.maximize,
                self.on_close,
                self.close_tip,
            ))
            .into_any_element()
    }
}

/// Кнопки окна — или ничего, когда их рисует система.
fn controls(
    window: &mut Window,
    cx: &App,
    minimize: bool,
    maximize: bool,
    on_close: Option<crate::Handler>,
    close_tip: Option<SharedString>,
) -> Option<impl IntoElement> {
    // На macOS кнопки окна рисует сама система, слева и поверх полосы; свои
    // стали бы вторым комплектом.
    if cfg!(target_os = "macos") || cfg!(target_family = "wasm") {
        return None;
    }
    // На Linux без клиентской отделки заголовок рисует оконный управитель — и
    // с ним свой комплект кнопок. Два крестика рядом — это не придирка, это
    // то, что человек увидит.
    #[cfg(target_os = "linux")]
    if !matches!(window.window_decorations(), Decorations::Client { .. }) {
        return None;
    }

    // Слово приложения — выбор, ответ платформы — запрет сверху: плиточный
    // управитель может не уметь ни свернуть, ни развернуть, и рисовать кнопку
    // в пустоту нельзя.
    let able = window.window_controls();
    let zoomed = window.is_maximized();

    Some(
        h_flex()
            .h_full()
            .items_center()
            .flex_shrink_0()
            .when(minimize && able.minimize, |this| {
                this.child(control(Control::Minimize, None, None, cx))
            })
            .when(maximize && able.maximize, |this| {
                this.child(control(
                    if zoomed {
                        Control::Restore
                    } else {
                        Control::Maximize
                    },
                    None,
                    None,
                    cx,
                ))
            })
            // Подпись есть только у крестика, и только когда он делает не
            // то, что обещает слово: у трёх знакомых кнопок окна подписей
            // нет нигде, и заводить их — объяснять очевидное.
            .child(control(Control::Close, on_close, close_tip, cx)),
    )
}
