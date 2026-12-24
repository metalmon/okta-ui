//! Полоса заголовка: своё содержимое слева, зазор для перетаскивания и
//! кнопки окна справа.
//!
//! **Зачем своя, когда у набора есть `TitleBar`.** Та спрашивает про кнопки
//! ПЛАТФОРМУ, а не приложение: `Window::window_controls()` — это «что умеет
//! система», и на Windows `maximize` там всегда `true`. Выключателя наружу
//! `TitleBar` не даёт (её `WindowControls` закрыт, из настроек только
//! `on_close_window`), так что окно, которому разворот на весь экран не
//! положен, погасить его не может ничем. Наша полоса берёт это выбором:
//! [`Chrome::maximize`] и [`Chrome::minimize`] — слово приложения, а ответ
//! платформы остаётся запретом сверху, не приказом.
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
    ParentElement, RenderOnce, SharedString, Styled, Window, WindowControlArea,
};
use gpui_component::h_flex;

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

    fn tip(self) -> SharedString {
        match self {
            Self::Minimize => "Свернуть".into(),
            Self::Maximize => "Развернуть".into(),
            Self::Restore => "Вернуть размер".into(),
            Self::Close => "Закрыть".into(),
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

/// Кнопка окна. `own` — действие зовущего вместо обычного (крестик, который
/// не закрывает, а прячет в трей, — не редкость).
fn control(kind: Control, own: Option<crate::Handler>, tip: Option<SharedString>) -> impl IntoElement {
    // Системе кнопку отдаём только тогда, когда своего действия у неё нет:
    // `window_control_area` на Windows значит «щелчок сюда — не мой», и
    // обработчик зовущего до неё бы не дошёл.
    let to_system = own.is_none() && cfg!(target_os = "windows");
    let button = crate::IconButton::bare(kind.id(), kind.icon())
        .tooltip(tip.unwrap_or_else(|| kind.tip()));
    let button = if to_system {
        button
    } else {
        button.on_click(move |event, window, cx| match &own {
            Some(handler) => handler(event, window, cx),
            None => kind.act(window),
        })
    };

    div()
        .when(to_system, |this| this.window_control_area(kind.area()))
        .child(button)
}

#[derive(IntoElement)]
pub struct Chrome {
    id: ElementId,
    children: Vec<AnyElement>,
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
            minimize: true,
            maximize: true,
            on_close: None,
            close_tip: None,
        }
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
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        h_flex()
            .id(self.id)
            .w_full()
            // Высота — от коробки, которую дал `Shell`. См. докстроку модуля.
            .h_full()
            .items_center()
            .pl(crate::theme::space::EDGE)
            .children(self.children)
            .child(div().flex_1().window_control_area(WindowControlArea::Drag))
            .children(controls(
                window,
                self.minimize,
                self.maximize,
                self.on_close,
                self.close_tip,
            ))
    }
}

/// Кнопки окна — или ничего, когда их рисует система.
fn controls(
    window: &mut Window,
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
            .items_center()
            .flex_shrink_0()
            .pr(crate::theme::space::EDGE_WINDOW_CONTROLS)
            .when(minimize && able.minimize, |this| {
                this.child(control(Control::Minimize, None, None))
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
                ))
            })
            .child(control(Control::Close, on_close, close_tip)),
    )
}
