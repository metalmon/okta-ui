//! Обычный диалог: коробка посреди окна, за ней окно приглушено, но видно.
//!
//! # Граница с «важным вопросом» (`ask.rs`)
//!
//! [`crate::Ask`] и [`Dialog`] — два разных ответа на один вопрос, кто
//! позвал и есть ли срок:
//!
//! - `Ask` отвечает за весь экран ПОТОМУ, что решение меняет доверие самого
//!   окна (кому верить на этом компьютере) — раздела и списка за ним этот
//!   вопрос не видит, пока на него не ответили, и срок у него свой, срок
//!   самой заявки (`Ask::deadline`, докстрока модуля `ask.rs`).
//! - `Dialog` ложится НА раздел, который уже открыт и остаётся открытым —
//!   окно за коробкой приглушено, но видно и никуда не делось. Срока у
//!   диалога нет вовсе, не «необязательный», а отсутствующий как предмет:
//!   закрыть коробку можно в любой момент, и то, что под ней, от этого не
//!   протухает.
//!
//! Отсюда и разница в запретах: у `Ask` меню и красный под прямым запретом
//! (сторож `tests/the_ask_has_no_menu_or_red.rs`) — там решение всегда
//! одно, да или нет, и второго пути к нему нет. У `Dialog` такого запрета
//! нет: его решение может быть необратимым («Отозвать», «Удалить»), а у
//! необратимого в этом ящике есть законный цвет (`button.rs`: «красная —
//! только для необратимого») — отбирать его здесь значило бы прятать от
//! человека то, что он отбирает решением. `Dialog` может быть и вовсе без
//! решения — просто сообщением ([`Dialog::has_foot`]) — и тогда крестик
//! единственный выход.
//!
//! # Строй
//!
//! Шапка — заголовок и ✕ (закрывает диалог тем же обработчиком, что и
//! тихая «Отмена» внизу — это один и тот же исход, не два). Тело — строка
//! [`Dialog::says`] о последствии и, при нужде, [`crate::Rows`]. Подвал
//! есть только там, где есть решение ([`Dialog::has_foot`]): нет действия —
//! нет и подвала, сообщение закрывают крестиком. Есть действие — оно
//! приходит в подвал не одно: рядом всегда тихая «Отмена»
//! ([`Dialog::cancel_label`]), потому что отмена — законный исход, а не
//! сорванное действие.
//!
//! # `Esc` — чужая клавиша, не третий обработчик
//!
//! Закрыть диалог можно крестиком, тихой «Отмена» и клавишей `Esc` — но
//! это не три обработчика, а один факт с тремя дверьми. Орган клавиатуру
//! не держит вовсе (ни поля, ни `key()`, как у [`crate::Panel`] во время
//! правки имени): `Esc` в этом ящике — забота зовущего приложения
//! (`examples/gallery.rs`, `KeyBinding::new("escape", ClosePanel, …)`),
//! и приложению достаточно направить её на тот же [`Dialog::on_close`],
//! что уже получили крестик и «Отмена» — заводить диалогу отдельное поле
//! под `Esc` значило бы хранить один факт закрытия на лишнем носителе.
//! `Ask` эту клавишу не трогает по той же причине: ни у одного из органов
//! ящика нет собственной клавиатуры, кроме [`crate::Panel`], которому
//! есть что терять — незаконченную правку имени.

use gpui::{
    div, prelude::FluentBuilder, px, App, ClickEvent, IntoElement, ParentElement, Pixels,
    RenderOnce, SharedString, Styled, Window,
};
use gpui_component::{h_flex, v_flex, ActiveTheme};

/// Надпись тихого выхода — один носитель на то, что рисуется в подвале и
/// что отдаёт [`Dialog::cancel_label`]: переписанная по месту строка рано
/// или поздно разойдётся с тем, что видит проба.
const CANCEL_LABEL: &str = "Отмена";

/// Поле коробки от края до содержимого, с каждой стороны.
///
/// Чертежа у этого органа нет, и мерить само число нечем: 20 выбрано на
/// глаз, тот же порядок, что поля [`crate::Panel`] (`px(18.)`/`px(22.)`
/// в `panel.rs`). Нижнюю границу оно не держит само по себе — держит
/// [`BOX_WIDTH`], и довод там.
const PAD: Pixels = px(20.);

/// Ширина коробки.
///
/// Само число выбрано, не вычислено — мерить его нечем. Но нижнюю границу
/// есть чем держать, и это независимый факт, а не круг: пол строк
/// [`crate::Rows`] в чертеже — 338 px, ниже него значения обрезаются молча
/// (тот же факт держит `PANEL_MIN` в `shell.rs`). 338 известен заранее и
/// сам от [`PAD`] или от этой константы не зависит; 400 минус поля по 20
/// с каждой стороны оставляет содержимому 360 — выше 338 с запасом. Будь
/// здесь 420 или 380, граница всё равно держалась бы — число для неё не
/// единственно верное, оно просто ей не противоречит.
const BOX_WIDTH: Pixels = px(400.);

#[derive(IntoElement)]
pub struct Dialog {
    title: SharedString,
    says: Option<SharedString>,
    rows: Option<crate::Rows>,
    action: Option<crate::Button>,
    on_close: Option<crate::Handler>,
}

impl Dialog {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            says: None,
            rows: None,
            action: None,
            on_close: None,
        }
    }

    /// Строка о ПОСЛЕДСТВИИ: что произошло («Код скопирован») или что
    /// случится при согласии («Доступ отозван для всех, кто им пользуется»)
    /// — а не переспрос «вы уверены?». Называющий вопрос зовущий решает
    /// заголовком ([`Dialog::new`]); эта строка остаётся его ответом, а
    /// не повтором того же сомнения другими словами.
    pub fn says(mut self, says: impl Into<SharedString>) -> Self {
        self.says = Some(says.into());
        self
    }

    /// Подробности при нужде — тот же плотный блок, что и в панели.
    pub fn rows(mut self, rows: crate::Rows) -> Self {
        self.rows = Some(rows);
        self
    }

    /// Основное действие подвала. Нет действия — нет подвала: диалог без
    /// него закрывают крестиком, и это законный исход сам по себе.
    pub fn action(mut self, action: crate::Button) -> Self {
        self.action = Some(action);
        self
    }

    /// Закрытие: зовётся и крестиком, и тихой «Отмена» — у обоих один
    /// исход, диалог закрылся без действия.
    pub fn on_close(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(std::rc::Rc::new(handler));
        self
    }

    /// Подвал есть только там, где есть решение: сообщение без действия
    /// закрывают крестиком, и пустая полоса отступа ему не нужна.
    pub fn has_foot(&self) -> bool {
        self.action.is_some()
    }

    /// Надпись тихого выхода подвала — та же, что рисует отрисовка; сторож
    /// `tests/the_dialog_closes_through_one_handler.rs` проверяет, что она
    /// не переписана там буквально вторым носителем.
    pub fn cancel_label(&self) -> &'static str {
        CANCEL_LABEL
    }
}

impl RenderOnce for Dialog {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let has_foot = self.has_foot();
        let cancel_label = self.cancel_label();
        let on_close_x = self.on_close.clone();
        let on_close_cancel = self.on_close.clone();

        v_flex()
            .size_full()
            .bg(t.overlay)
            .items_center()
            .justify_center()
            .child(
                v_flex()
                    .w(BOX_WIDTH)
                    .bg(t.popover)
                    .border_1()
                    .border_color(t.border)
                    .rounded(t.radius_lg)
                    .shadow_lg()
                    .p(PAD)
                    .gap(px(14.))
                    .child(
                        h_flex()
                            .items_start()
                            .gap_2()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(crate::theme::size::PANEL)
                                    .font_weight(crate::theme::weight::HEADING)
                                    .child(self.title),
                            )
                            .child(
                                crate::IconButton::bare("dialog-close", "icons/x.svg").on_click(
                                    move |e, window, cx| {
                                        if let Some(h) = &on_close_x {
                                            h(e, window, cx)
                                        }
                                    },
                                ),
                            ),
                    )
                    .when_some(self.says, |this, says| {
                        this.child(div().text_size(crate::theme::size::ITEM).child(says))
                    })
                    .when_some(self.rows, |this, rows| this.child(rows))
                    .when(has_foot, |this| {
                        this.child(
                            h_flex()
                                .w_full()
                                .items_center()
                                .gap_2()
                                .child(div().flex_1())
                                .child(
                                    crate::Button::new("dialog-cancel", cancel_label).on_click(
                                        move |e, window, cx| {
                                            if let Some(h) = &on_close_cancel {
                                                h(e, window, cx)
                                            }
                                        },
                                    ),
                                )
                                .when_some(self.action, |this, action| this.child(action)),
                        )
                    }),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dialog_without_an_action_is_a_message() {
        assert!(
            !Dialog::new("Код скопирован").has_foot(),
            "сообщению решать нечего — закрывают крестиком, подвал ему не нужен"
        );
    }

    #[test]
    fn an_action_brings_the_quiet_way_out_with_it() {
        let d = Dialog::new("Отозвать разрешение?").action(crate::Button::new("revoke", "Отозвать"));
        assert!(d.has_foot(), "у действия есть подвал — решать есть что");
        assert_eq!(
            d.cancel_label(),
            "Отмена",
            "отмена — законный исход, и у неё своё слово"
        );
    }
}
