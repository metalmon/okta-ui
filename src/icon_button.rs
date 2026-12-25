//! Кнопка со значком: в шапке раздела и в шапке панели.
//!
//! Два рода, оба из чертежа (`mock-ui.css`, `spec-tokens.md`):
//!
//! | Род | Размер | Рамка | Значок |
//! |---|---|---|---|
//! | [`IconButton::head`] (`.hb`) | 33×33 | `line`, при наведении `strong` | 18 |
//! | [`IconButton::bare`] (`.ico`) | 30×30 | нет | 15 |
//!
//! Круглых кнопок в окне нет: скругление у всех органов одно, 4.

use gpui::{
    div, prelude::FluentBuilder, px, App, ClickEvent, ElementId, InteractiveElement, IntoElement,
    MouseButton, ParentElement, Pixels, RenderOnce, SharedString, StatefulInteractiveElement,
    Styled, Window,
};
use gpui_component::{ActiveTheme, Icon};
use std::rc::Rc;

#[derive(IntoElement)]
pub struct IconButton {
    id: ElementId,
    icon: SharedString,
    bordered: bool,
    size: Pixels,
    glyph: Pixels,
    enabled: bool,
    /// Горит, пока открыто то, что эта кнопка открыла. Всплывашка набора
    /// ставит это сама.
    selected: bool,
    /// Чем кнопка названа для человека: см. [`IconButton::tooltip`].
    tooltip: Option<SharedString>,
    on_click: Option<crate::Handler>,
}

impl gpui_component::Selectable for IconButton {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl IconButton {
    /// Кнопка шапки раздела: с рамкой, на подложке панели.
    pub fn head(id: impl Into<ElementId>, icon: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon: icon.into(),
            bordered: true,
            size: px(33.),
            glyph: px(18.),
            enabled: true,
            selected: false,
            tooltip: None,
            on_click: None,
        }
    }

    /// Кнопка без рамки: «ещё», «закрыть», стрелка возврата.
    pub fn bare(id: impl Into<ElementId>, icon: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon: icon.into(),
            bordered: false,
            // Крупнее чертёжных 26: см. `theme::height::GLYPH_BOX`.
            size: crate::theme::height::GLYPH_BOX,
            glyph: px(15.),
            enabled: true,
            selected: false,
            tooltip: None,
            on_click: None,
        }
    }

    /// Своя коробка и свой значок — для стрелки возврата: она крупнее
    /// прочих кнопок без рамки (`.foot .back` в чертеже — 33).
    pub fn sized(mut self, box_size: Pixels, glyph: Pixels) -> Self {
        self.size = box_size;
        self.glyph = glyph;
        self
    }

    /// Недоступная кнопка: видна, но не нажимается и клавиатурой не берётся.
    ///
    /// Убрать её совсем нельзя — место, где была стрелка возврата, не должно
    /// пустовать и прыгать; но обещать действие, которого нет, тоже нельзя.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Чем кнопка названа для человека.
    ///
    /// У кнопки со значком и без подписи имени нет вовсе: значок говорит
    /// тому, кто уже знает, и молчит тому, кто нет. Это не украшение —
    /// без подсказки такую кнопку находят перебором, а находят её не все.
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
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

impl RenderOnce for IconButton {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        // **Кнопка без действия и без имени мертва для руки и для глаза.**
        // Своего нажатия законно нет у триггера всплывашки — его открывает
        // сам `Menu`, — но у триггера обязана быть подсказка: она его
        // единственное имя (докстрока `tooltip`). Кнопка, у которой нет ни
        // того, ни другого, не делает ничего и не называет себя ничем;
        // именно такая стояла в шапке ВИТРИНЫ, то есть в образце.
        debug_assert!(
            self.on_click.is_some() || self.tooltip.is_some(),
            "у кнопки со значком нет ни своего нажатия, ни подсказки: нажатие законно отсутствует только у триггера меню, но имя у него быть обязано"
        );
        let t = cx.theme();
        let bordered = self.bordered;
        let enabled = self.enabled;
        let selected = self.selected;
        let has_own_click = self.on_click.is_some();

        div()
            .id(self.id)
            // Кнопку берут и с клавиатуры: Tab доводит, рамка показывает, где
            // он. Рамка стоит всегда и у не сфокусированной прозрачна - иначе
            // фокус сдвигал бы кнопку на пиксель.
            .when(enabled, |this| {
                this.tab_index(0).focus_visible(|s| s.border_color(t.ring))
            })
            // Нажатие дальше кнопки не идёт — но ТОЛЬКО у кнопки со своим
            // нажатием. Полоса заголовка окна ставит «тащить окно» на нажатие
            // в любом своём месте и трогается с первым же движением мыши:
            // кнопку в ней нажать было бы нельзя — дрогнувшая рука уводила бы
            // окно вместо нажатия. Приём и довод у набора те же
            // (`gpui-component`, кнопки управления окном).
            //
            // А кнопка БЕЗ своего нажатия — это чей-то триггер (`Menu` берёт
            // её по умолчанию), и нажатие ей надо пропустить наверх, к
            // всплывашке: иначе меню не открывается вовсе. Различие и есть
            // мера: кто сам отвечает на нажатие, тот его и гасит.
            .when(enabled && has_own_click, |this| {
                this.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            })
            // Подсказка у кнопки со значком — её единственное имя. Берётся у
            // набора, как всплывание у `Menu`: это поведение окна, а не наше
            // украшение.
            .when_some(self.tooltip, |this, text| {
                this.tooltip(move |window, cx| {
                    gpui_component::tooltip::Tooltip::new(text.clone()).build(window, cx)
                })
            })
            .border_1()
            .border_color(gpui::transparent_white())
            .flex_shrink_0()
            .size(self.size)
            .rounded(t.radius)
            .flex()
            .items_center()
            .justify_center()
            .when(enabled, |this| this.cursor_pointer())
            .when(bordered, |this| {
                this.border_color(t.border)
                    .bg(t.popover)
                    .text_color(t.foreground)
                    // При наведении рамка темнеет, подложка светлеет — так в
                    // чертеже: кнопка отзывается, но не загорается цветом.
                    .when(enabled, |this| this.hover(|s| s.bg(t.background)))
            })
            .when(!bordered, |this| this.text_color(crate::theme::caption(cx)))
            .when(!bordered && enabled, |this| this.hover(|s| s.bg(t.accent)))
            // Пока открыто то, что она открыла, кнопка остаётся нажатой:
            // иначе непонятно, чьё это меню.
            // Кнопка с открытым меню — ЧАСТЬ меню, а не сосед. Она берёт его
            // цвет и срезает нижние углы: шва между ними нет, и всплывашка
            // читается как выросшая из кнопки, а не положенная рядом. Приём
            // тот же, каким панель уходит правым краем заподлицо с окном.
            //
            // **Предел назван:** углы срезаются снизу, то есть для меню,
            // которое открывается ВНИЗ. В ящике вверх открывается одно — ряд
            // «кто и где» в подвале рейки, — и триггер там не эта кнопка, а
            // `Who`. Появится кнопка с меню вверх — срезать придётся верхние,
            // и тогда у неё заведётся ручка; заводить её впрок незачем.
            .when(selected, |this| {
                this.bg(t.popover)
                    .rounded_bl(px(0.))
                    .rounded_br(px(0.))
                    // Обводка с трёх сторон: снизу её нет, там меню. Рамка у
                    // кнопки стоит ВСЕГДА (прозрачная, ради фокуса), поэтому
                    // низ надо не «не ставить», а снять шириной — иначе цвет
                    // красит все четыре стороны и кнопка замыкается в свою
                    // коробку рядом с меню.
                    .border_color(t.border)
                    .border_b(px(0.))
            })
            // Недоступная уходит в цвет линии: видно, что место занято, и
            // видно, что нажимать нечего.
            .when(!enabled, |this| this.text_color(t.border))
            .child(Icon::empty().path(self.icon).size(self.glyph))
            .when_some(self.on_click.filter(|_| enabled), |this, handler| {
                this.on_click(move |event, window, cx| handler(event, window, cx))
            })
    }
}
