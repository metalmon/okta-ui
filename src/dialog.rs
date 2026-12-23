//! Обычный диалог: содержимое для слоя набора, не свой орган поверх окна.
//!
//! # Граница с «важным вопросом» (`ask.rs`)
//!
//! Граница с [`crate::Ask`] («есть ли срок», «где каждый живёт», «кто
//! позвал») целиком изложена в докстроке модуля `ask.rs` — второй
//! докстроки того же факта здесь нет.
//!
//! # Строй держит набор, содержимое — мы
//!
//! Коробку посреди окна, приглушение фона за ней, закрытие по `Esc` и по
//! щелчку мимо — всё это уже умеет `gpui_component::dialog::Dialog` и
//! `Window::open_dialog` (прочитано по исходнику набора: `dialog/dialog.rs`,
//! `root.rs`, `window_ext.rs`). Писать это заново значило бы переписать
//! то же самое набором же данных, только нашим и неполным: слоя, которым
//! стек диалогов рисует себя, у нас никогда и не было бы. Наше здесь —
//! только то, чего у набора нет:
//!
//! - правило содержимого: строка называет ПОСЛЕДСТВИЕ, не переспрашивает
//!   («вы уверены?» запрещено тем же законом, что у `Ask`);
//! - подвал только там, где есть решение ([`Dialog::has_foot`]), и решение
//!   приходит не одно: тихая «Отмена» ([`Dialog::cancel_label`]) рядом с
//!   действием — отмена законный исход, а не сорванное действие;
//! - оба выхода, которые рисуем мы (крестик — у набора готовый, «Отмена» —
//!   наша), закрывают диалог ОДНИМ обработчиком, а не двумя, которые
//!   однажды разойдутся.
//!
//! # Кто открывает — факт для зовущего, не для нашего пересказа
//!
//! [`Dialog`] не зовёт `window.open_dialog` сам: у него при разборе нет ни
//! окна, ни причины решать, КОГДА открыться — это решает зовущий (клик по
//! кнопке, ответ сети, что угодно). [`Dialog::apply`] лишь переносит
//! описанное содержимое на `gpui_component::dialog::Dialog`, который уже
//! открыт набором; как это выглядит вместе, см. докстроку `apply` — там,
//! где зовущий это увидит, когда откроет диалог сам.

use gpui::{div, prelude::FluentBuilder, px, App, ClickEvent, ElementId, ParentElement, Pixels, SharedString, Styled, Window};
use gpui_component::{h_flex, WindowExt};

/// Надпись тихого выхода — один носитель на то, что рисует [`Dialog::apply`]
/// и что отдаёт [`Dialog::cancel_label`]: переписанная по месту строка рано
/// или поздно разойдётся с тем, что видит проба.
const CANCEL_LABEL: &str = "Отмена";

/// Поле коробки, которое [`Dialog::apply`] отдаёт набору через `.p(PAD)`.
///
/// Чертежа у этого органа нет, и мерить само число нечем: 20 выбрано на
/// глаз, тот же порядок, что поля [`crate::Panel`] (`px(18.)`/`px(22.)`
/// в `panel.rs`). Нижнюю границу содержимого (см. [`BOX_WIDTH`]) держат
/// ОБЕ константы разом, не одна из них в одиночку: подними это число до
/// 40, не трогая [`BOX_WIDTH`], и граница сломалась бы — проба
/// `the_box_fits_the_rows_floor` держит это замером, а не прозой.
const PAD: Pixels = px(20.);

/// Ширина коробки, которую [`Dialog::apply`] отдаёт набору через
/// `.w(BOX_WIDTH)` (у набора своя умолчальная — 448, наша своя).
///
/// Само число выбрано, не вычислено — мерить его нечем, как и [`PAD`].
/// Но нижнюю границу есть чем держать: пол строк [`crate::Rows`] в
/// чертеже — 338 px, ниже него значения обрезаются молча (тот же факт
/// держит `PANEL_MIN` в `shell.rs`), и сам 338 ни от [`PAD`], ни от этой
/// константы не зависит. А вот держит ли ГРАНИЦУ эта пара чисел —
/// зависит от обеих разом (`BOX_WIDTH − 2·PAD ≥ 338`): проба
/// `the_box_fits_the_rows_floor` проверяет именно это сложение, а не
/// только то, что числа когда-то были подобраны с запасом.
const BOX_WIDTH: Pixels = px(400.);

pub struct Dialog {
    id: ElementId,
    title: SharedString,
    says: Option<SharedString>,
    rows: Option<crate::Rows>,
    action: Option<crate::Button>,
    on_close: Option<crate::Handler>,
}

impl Dialog {
    /// `id` — личность ЭТОГО диалога, не слова на экране: набор умеет
    /// держать несколько диалогов разом (`root.rs`, `active_dialogs` —
    /// стек, не один слот), и рисует их сиблингами в одном списке. Без
    /// своего `id` у «Отмена» остался бы постоянный опознаватель, и два
    /// одновременно открытых диалога столкнулись бы им в одном перечне —
    /// тот же разряд, по которому [`crate::Ask`] уже завёл `id` заявки.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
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

    /// Закрытие: зовётся и крестиком набора, и нашей тихой «Отмена» — у
    /// обоих один исход, диалог закрылся без действия.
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

    /// Надпись тихого выхода подвала — та же, что рисует [`Dialog::apply`];
    /// сторож `tests/the_dialog_closes_through_one_handler.rs` проверяет,
    /// что она не переписана там буквально вторым носителем.
    pub fn cancel_label(&self) -> &'static str {
        CANCEL_LABEL
    }

    /// Переносит описанное содержимое на диалог набора, уже открытый
    /// `window.open_dialog`. Зовущий зовёт сам, примерно так:
    ///
    /// ```ignore
    /// window.open_dialog(cx, move |dialog, window, cx| {
    ///     okta_ui::Dialog::new("revoke", "Отозвать разрешение?")
    ///         .says("Доступ отозван для всех, кто им пользуется")
    ///         .action(okta_ui::Button::new("do", "Отозвать").primary())
    ///         .on_close(|_, _, _| { /* ... */ })
    ///         .apply(dialog)
    /// });
    /// ```
    ///
    /// `apply` не открывает ничего сам: у него нет причины решать, КОГДА
    /// это нужно — решает зовущий. Слой, приглушение фона, `Esc` и щелчок
    /// мимо — умолчания самого набора (`overlay`, `overlay_closable`,
    /// `keyboard`), здесь они не названы ни разу, потому что не наши. `cx`
    /// и `window` ему тоже не нужны: содержимое, которое он кладёт на
    /// диалог, красит себя само, при своей собственной отрисовке позже.
    pub fn apply(self, dialog: gpui_component::dialog::Dialog) -> gpui_component::dialog::Dialog {
        debug_assert!(
            self.on_close.is_some(),
            "у диалога нет on_close — набор закроет его по Esc, щелчку мимо и крестику молча, а зовущий не узнает, что он закрылся"
        );

        let has_foot = self.has_foot();
        let cancel_label = self.cancel_label();
        let cancel_id = ElementId::from((self.id.clone(), "cancel"));
        let on_close_for_dialog = self.on_close.clone();
        let on_close_for_cancel = self.on_close;

        dialog
            .title(self.title)
            .w(BOX_WIDTH)
            .p(PAD)
            .when_some(self.says, |d, says| {
                d.child(div().text_size(crate::theme::size::ITEM).child(says))
            })
            .when_some(self.rows, |d, rows| d.child(rows))
            .on_close(move |e, window, cx| {
                if let Some(h) = &on_close_for_dialog {
                    h(e, window, cx)
                }
            })
            // Внешний гейт решает, есть ли сама строка подвала с её
            // отступом; `when_some` внутри — отдельная развилка о том,
            // какое дитя в неё встанет (приём `Panel`: `has_foot()` уже
            // гарантирует `self.action.is_some()`, но это две РАЗНЫЕ
            // развилки — есть ли подвал и что в нём — а не вторая мера
            // одного факта, названная дважды).
            .when(has_foot, |d| {
                d.footer(
                    h_flex()
                        .w_full()
                        .items_center()
                        .gap_2()
                        .child(div().flex_1())
                        // `window.close_dialog` — не обход канонического пути,
                        // а он сам: `WindowExt` отдаёт наружу только его,
                        // `request_close`/`defer_close_dialog`, которыми
                        // закрываются двери набора (X, Esc, щелчок мимо), у
                        // `Dialog` и `WindowState` не `pub` вовсе (крейт-
                        // приватны, dialog.rs:540, root.rs:287) — не наша
                        // ручка. Уведомление (`on_close`) и возврат фокуса у
                        // обоих путей те же; чего нет у нашего — затухания
                        // при закрытии, и это видно только живым снимком, у
                        // которого ещё не было случая.
                        .child(
                            crate::Button::new(cancel_id, cancel_label).on_click(
                                move |e, window, cx| {
                                    window.close_dialog(cx);
                                    if let Some(h) = &on_close_for_cancel {
                                        h(e, window, cx)
                                    }
                                },
                            ),
                        )
                        .when_some(self.action, |this, action| this.child(action)),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `PAD` и `BOX_WIDTH` оба выбраны на глаз — проба не об этом.
    /// Она о сложении: содержимому коробки (`BOX_WIDTH` минус поля по
    /// `PAD` с каждой стороны) нельзя оказаться уже пола строк `Rows`
    /// (338 px, чертёж) — иначе значения в них обрежутся молча. Это
    /// держит оба числа разом, не одно из них.
    #[test]
    fn the_box_fits_the_rows_floor() {
        let content = f32::from(BOX_WIDTH) - 2. * f32::from(PAD);
        assert!(
            content >= 338.,
            "содержимому коробки не хватает ширины для строк Rows: {content} < 338"
        );
    }

    #[test]
    fn a_dialog_without_an_action_is_a_message() {
        assert!(
            !Dialog::new("copied", "Код скопирован").has_foot(),
            "сообщению решать нечего — закрывают крестиком, подвал ему не нужен"
        );
    }

    #[test]
    fn an_action_brings_the_quiet_way_out_with_it() {
        let d = Dialog::new("revoke", "Отозвать разрешение?")
            .action(crate::Button::new("revoke-do", "Отозвать"));
        assert!(
            d.has_foot(),
            "без подвала у действия нет тихого выхода — отменить было бы нечем, кроме крестика и Esc, и путь отказа исчез бы с глаз"
        );
        assert_eq!(
            d.cancel_label(),
            "Отмена",
            "отмена — законный исход, и у неё своё слово"
        );
    }

    /// `apply` требует настоящий `gpui_component::dialog::Dialog`
    /// (`Dialog::new` берёт `&mut App` ради `FocusHandle`), а значит и
    /// настоящий контекст — тот же, что заведён для проб темы (`theme.rs`,
    /// `#[gpui::test]`/`TestAppContext`). Паника взята средством языка
    /// (`#[should_panic]`), не своей ловушкой: `catch_unwind` потребовал
    /// бы `Debug` у значения, которого набор не даёт, и свою замену
    /// пришлось бы городить ради того, что уже есть готовым.
    ///
    /// Живёт только в отладочной сборке (`#[cfg(debug_assertions)]`):
    /// `debug_assert!` в выпускной пропадает, и эта проба, ожидая от
    /// него панику, падала бы под `--release` не по вине самого
    /// `debug_assert!`, а по вине режима — ту же ошибку легко принять
    /// за первую и снять совсем не то.
    ///
    /// **Предел приёма, не недоделка — назван точно, а не как показалось
    /// сперва.** `expected` сверяет начало сообщения паники с указанной
    /// подстрокой — не весь текст целиком, но и не голый факт паники без
    /// довода вовсе. Хвост настоящего сообщения (`— набор закроет его по
    /// Esc, …`) этим не проверяется: паника с тем же началом, но другим
    /// хвостом, тоже зачлась бы. Это цена самого средства, а не причина
    /// заводить рядом `catch_unwind` ради хвоста.
    #[cfg(debug_assertions)]
    #[gpui::test]
    #[should_panic(expected = "у диалога нет on_close")]
    fn an_unnotified_close_panics_in_debug(cx: &mut gpui::TestAppContext) {
        cx.update(|cx| {
            gpui_component::init(cx);
            let dialog = gpui_component::dialog::Dialog::new(cx);
            Dialog::new("x", "y").apply(dialog);
        });
    }
}
