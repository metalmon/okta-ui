//! Кнопка с надписью. Два рода: обычная и главная.
//!
//! Числа из чертежа (`spec-tokens.md`): высота 33, поля по 14, скругление 4,
//! кегль 13,5. Главная — на тёмной подложке `primary`.
//!
//! Внизу панели кнопка **одна**: «при исправном кнопки может не быть вовсе»
//! (`spec-gpui-screens.md`). Красная — только для необратимого.

use gpui::{
    div, prelude::FluentBuilder, px, App, ClickEvent, ElementId, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, SharedString, StatefulInteractiveElement, Styled, Window,
};
use gpui_component::ActiveTheme;
use std::rc::Rc;

/// Ширина главной кнопки в подвале панели. Постоянная по договору спеки:
/// «ширина постоянная, текст по центру» — чтобы кнопка не прыгала от длины
/// слова при переходе между панелями. Число из чертежа (`.foot .btn.primary`).
pub const FOOT_WIDTH: f32 = 168.;

/// Род кнопки.
#[derive(Default, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Обычная: светлая, с рамкой.
    #[default]
    Plain,
    /// Главная в панели: тёмная.
    Primary,
}

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    kind: Kind,
    fixed: bool,
    /// Цена нажатия: см. [`Button::tooltip`].
    tooltip: Option<SharedString>,
    /// Дело идёт прямо сейчас: см. [`Button::busy`].
    busy: bool,
    /// Во всю ширину родителя: см. [`Button::full`].
    wide: bool,
    enabled: bool,
    on_click: Option<crate::Handler>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind: Kind::Plain,
            fixed: false,
            wide: false,
            enabled: true,
            tooltip: None,
            busy: false,
            on_click: None,
        }
    }

    pub fn primary(mut self) -> Self {
        self.kind = Kind::Primary;
        self
    }

    /// Кнопка подвала панели: постоянной ширины.
    pub fn foot(mut self) -> Self {
        self.fixed = true;
        self
    }

    /// Кнопка во всю ширину формы, отдельной строкой.
    ///
    /// Вторая из двух законных форм кнопки у поля (закон окна,
    /// `interface-blocks.md`): либо значок вплотную справа от поля
    /// ([`crate::Field::action`]), либо вот эта — во всю ширину под полями.
    /// Третьей формы — кнопки со словом рядом с полем через зазор — закон не
    /// знает, а витрина собирала её до 0.9.0 и тем учила неверному.
    pub fn full(mut self) -> Self {
        self.wide = true;
        self
    }

    /// Можно ли нажать. Выключенная кнопка **остаётся на месте и остаётся
    /// читаемой**: пропадающая кнопка — это дырка в раскладке, а причину,
    /// почему нельзя, раздел говорит рядом словами.
    /// Цена нажатия, сказанная ДО щелчка.
    ///
    /// **Это не имя кнопки** — имя у неё есть, оно написано на ней. Подсказка
    /// здесь говорит, чего нажатие будет стоить: «старый ключ перестанет
    /// работать», «несохранённое пропадёт». Такое не пишут на самой кнопке —
    /// подпись стала бы фразой, — и не узнают после нажатия.
    ///
    /// Отсюда и разница с [`crate::IconButton::tooltip`]: там подсказка —
    /// единственное имя, и без неё кнопки не бывает; здесь она добавляет к
    /// имени цену, и нужна далеко не всякой.
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    /// Дело этой кнопки ИДЁТ ПРЯМО СЕЙЧАС.
    ///
    /// Кнопка при этом не нажимается — второй раз запускать нечего, — и
    /// говорит об этом многоточием после слова: тем же знаком, которым
    /// «идёт работа» сказано у отметки ([`crate::Mark::Busy`]) и в журнале.
    /// Второго словаря на тот же факт ящик не заводит.
    ///
    /// **Кружка-вертушки нет.** Крутящийся значок обещает, что ход виден
    /// здесь, — а он виден полосой доли ([`crate::Share`]) или строкой
    /// журнала, там, где у хода есть число и имя. Кнопка говорит одно: её
    /// дело занято.
    pub fn busy(mut self, busy: bool) -> Self {
        self.busy = busy;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        // Занятая кнопка не нажимается: второй раз запускать нечего.
        let enabled = self.enabled && !self.busy;
        let label = if self.busy {
            SharedString::from(format!("{}…", self.label))
        } else {
            self.label
        };
        // **Выключенная ГЛАВНАЯ теряет заливку.** Правило «выключенное
        // читается одним признаком — цветом надписи» верно, пока кнопка
        // светлая. У главной заливка цветная (жёлтая), и приглушённая
        // надпись на ней становится нечитаемой — владелец поймал это на
        // снимке «Сохранить». А заодно и неправдой: ярко-жёлтая кнопка
        // обещает главное действие, которого сейчас нет.
        //
        // Поэтому выключенная главная выглядит выключенной обычной: ни
        // заливки, ни обещания.
        let (bg, fg, border) = match self.kind {
            Kind::Plain => (t.background, t.foreground, Some(t.border)),
            Kind::Primary if !enabled => (t.background, t.foreground, Some(t.border)),
            Kind::Primary => (t.primary, t.primary_foreground, None),
        };
        div()
            .id(self.id)
            // Нажимают и с клавиатуры. Рамка фокуса поверх своей: у кнопки с
            // заливкой своей рамки нет, и рисовать её только в фокусе значило
            // бы двигать кнопку на пиксель.
            .when(enabled, |this| this.tab_index(0))
            .border_1()
            .border_color(gpui::transparent_white())
            .focus_visible(|s| s.border_color(t.ring))
            .flex_shrink_0()
            .h(crate::theme::height::CONTROL)
            .map(|this| {
                if self.wide {
                    this.w_full()
                } else if self.fixed {
                    this.w(px(FOOT_WIDTH))
                } else {
                    this.px(px(14.))
                }
            })
            .rounded(t.radius)
            .flex()
            .items_center()
            .justify_center()
            .when(enabled, |this| this.cursor_pointer())
            .bg(bg)
            // Выключенная читается как выключенная одним признаком — цветом
            // надписи: двигать её, прятать или рисовать серым пятном значило
            // бы менять раскладку от состояния.
            .text_color(if enabled { fg } else { crate::theme::caption(cx) })
            .text_size(crate::theme::size::ITEM)
            .when_some(border, |this, color| this.border_color(color))
            .when(enabled, |this| this.hover(|s| s.opacity(0.9)))
            .child(label)
            // Цена нажатия — подсказкой, и она видна ДАЖЕ у выключенной
            // кнопки: «почему нельзя» человек спрашивает именно тогда, когда
            // нельзя.
            .when_some(self.tooltip, |this, text| {
                this.tooltip(move |window, cx| {
                    gpui_component::tooltip::Tooltip::new(text.clone()).build(window, cx)
                })
            })
            .when_some(self.on_click.filter(|_| enabled), |this, handler| {
                this.on_click(move |event, window, cx| handler(event, window, cx))
            })
    }
}
