//! Панель просмотра: шапка, содержимое, подвал.
//!
//! Строй у всех панелей один, и держать его должен орган, а не память
//! пятнадцати разделов:
//!
//! - **шапка** — заголовок, подзаголовок, троеточие (если у панели есть меню)
//!   и крестик закрытия. Крестик есть **всегда** — кроме правки имени,
//!   читай ниже, почему он снят;
//! - **содержимое** — своё у каждого раздела;
//! - **подвал** — стрелка возврата слева, действие справа (кроме правки
//!   имени — возврат такой же выход, как крестик, см. ниже). Кнопка внизу
//!   **одна**: перезапускать исправное незачем, и у таких панелей её нет
//!   вовсе (`spec-gpui-screens.md`). Она не выход из панели и правки не
//!   боится — её не снимают.
//!
//! Троеточие показывают только там, где меню есть: пустая кнопка обещает
//! действия, которых нет.
//!
//! # Правка имени на месте
//!
//! Там, где панель умеет обе ручки правки — [`Panel::on_rename_start`] и
//! [`Panel::on_rename`] разом, — у заголовка три состояния:
//! покой (просто имя), наведение (имя плюс значок правки — место под него
//! занято всегда, он только скрыт, иначе заголовок прыгал бы при наведении)
//! и правка (поле вместо имени, ✓ и ✕ вместо значка). Три нажатия — три
//! разных обработчика: карандаш начинает правку через
//! [`Panel::on_rename_start`], ✓ принимает её через [`Panel::on_rename`], а
//! ✕ отменяет через [`Panel::on_rename_cancel`]. Все три лишь сообщают о
//! нажатии — состояние `renaming` панель не переключает сама, это держит
//! зовущий (тот же закон, что у выключателя `Chip`). Пока правка идёт,
//! у панели **нет выходов** — меню, крестик и возврат сняты: уйти из
//! панели во время правки значит потерять набранное молча, а возврат из
//! подвала — такой же выход, как крестик из шапки. Мера одна —
//! [`Panel::shows_exits`] — и держит все три двери разом, а не обещание в
//! докстроке. Действие в подвале («Сохранить» и подобное) выходом не
//! является и не снимается.
//!
//! `Esc` в покое панели не её: окно уже прячет себя по этой клавише
//! (`examples/gallery.rs`, `KeyBinding::new("escape", ClosePanel, …)`).
//! [`Panel::key`] поэтому отвечает [`KeyAnswer::NotMine`], пока правки нет, и
//! берёт клавишу на себя только во время неё.
//!
//! Поле — тот же носитель ввода, что у [`crate::Find`]: `Entity<InputState>`
//! живёт у зовущего, [`Panel::name_field`] лишь привязывает к нему `Input`.
//! Это отдельный факт от [`Panel::renaming`] — один говорит, идёт ли правка,
//! другой — откуда берётся набранное; правка без привязанного поля тоже
//! законна и остаётся прежним статичным показом имени.

use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, ClickEvent, Entity, InteractiveElement,
    IntoElement, Keystroke, ParentElement, RenderOnce, SharedString, Styled, Window,
};
use gpui_component::{
    h_flex,
    input::{Input, InputState},
    v_flex, ActiveTheme,
};
use std::rc::Rc;

type Handler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type RenameHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// То, что уйдёт в `on_rename` при принятии: значение привязанного поля,
/// если оно есть, иначе — прежнее имя.
///
/// Свободная функция, а не метод `Panel`: читается в момент клика по ✓, а
/// тот живёт в `'static`-замыкании без доступа к `&self` — значение могло
/// измениться уже после отрисовки, поэтому читать его нужно здесь, а не
/// заранее. Так она же проверяется пробой напрямую, и это ровно то, что
/// вызывает `render` — не параллельная копия того же решения.
fn accepted_name(
    field: Option<&Entity<InputState>>,
    title: &SharedString,
    cx: &App,
) -> SharedString {
    match field {
        Some(state) => state.read(cx).value(),
        None => title.clone(),
    }
}

/// Ответ панели на клавишу: берёт ли она её на себя, и как.
///
/// Заведён отдельно от любых действий окна: `Esc` в окне уже занят — прячет
/// окно, — и значит один и тот же `Esc` должен разойтись по смыслу в
/// зависимости от того, идёт ли правка. Панель не знает про keymap окна,
/// поэтому отвечает значением, а зовущий сам решает, что с ним делать.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyAnswer {
    /// Принять правку (`Enter`).
    Accept,
    /// Отменить правку (`Esc`, пока правка идёт).
    Cancel,
    /// Клавиша панели не принадлежит — зовущий волен отвечать сам.
    NotMine,
}

#[derive(IntoElement)]
pub struct Panel {
    title: SharedString,
    crumb: Option<SharedString>,
    action: Option<crate::Button>,
    /// Второе действие подвала: см. [`Panel::second`].
    second: Option<crate::Button>,
    menu: Option<crate::Menu>,
    on_close: Option<Handler>,
    on_back: Option<Handler>,
    on_rename: Option<RenameHandler>,
    on_rename_start: Option<Handler>,
    on_rename_cancel: Option<Handler>,
    renaming: bool,
    name_field: Option<Entity<InputState>>,
    children: Vec<AnyElement>,
}

impl Panel {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            crumb: None,
            action: None,
            second: None,
            menu: None,
            on_close: None,
            on_back: None,
            on_rename: None,
            on_rename_start: None,
            on_rename_cancel: None,
            renaming: false,
            name_field: None,
            children: Vec::new(),
        }
    }

    /// Вторая строка шапки: чем эта запись является, а не повтор заголовка.
    pub fn crumb(mut self, crumb: impl Into<SharedString>) -> Self {
        self.crumb = Some(crumb.into());
        self
    }

    /// Действие внизу справа. Нет действия — нет и кнопки.
    /// Второе действие подвала, левее главного.
    ///
    /// Законное исключение из правила «в подвале возврат слева и ОДНА
    /// значимая кнопка справа»: у формы ЗАВЕДЕНИЯ возврата нет — возвращаться
    /// некуда, предмета ещё не существует, — и его место занимает отказ
    /// («Отмена» рядом с «Создать»). Для всех прочих панелей второе действие
    /// не нужно: там слева стоит возврат.
    pub fn second(mut self, button: crate::Button) -> Self {
        self.second = Some(button);
        self
    }

    pub fn action(mut self, button: crate::Button) -> Self {
        self.action = Some(button);
        self
    }

    /// Меню по трём точкам. Пустое не показывается вовсе: кнопка без меню
    /// обещает действия, которых нет.
    pub fn menu(mut self, menu: crate::Menu) -> Self {
        self.menu = (!menu.is_empty()).then_some(menu);
        self
    }

    pub fn on_close(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// Стрелка возврата слева внизу.
    pub fn on_back(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_back = Some(Rc::new(handler));
        self
    }

    /// Разрешает правку имени на месте и даёт обработчик принятого имени.
    /// Без зова ни значка правки, ни поля, ни перехвата клавиш нет вовсе —
    /// прежнее поведение панели не меняется.
    pub fn on_rename(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_rename = Some(Rc::new(handler));
        self
    }

    /// Клик по значку карандаша: начинает правку. Ручка только сообщает о
    /// нажатии — переключает ли она `renaming(true)`, решает зовущий, как
    /// и у `on_rename`/`on_rename_cancel`; сама панель между кадрами не
    /// живёт.
    pub fn on_rename_start(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_rename_start = Some(Rc::new(handler));
        self
    }

    /// Клик по ✕ во время правки: отменяет её. Тоже лишь сообщает о
    /// нажатии — откат `renaming(false)` остаётся за зовущим.
    pub fn on_rename_cancel(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_rename_cancel = Some(Rc::new(handler));
        self
    }

    /// Переключает панель между покоем/наведением и правкой. Состояние
    /// держит зовущий — сама панель не переживает между кадрами.
    pub fn renaming(mut self, renaming: bool) -> Self {
        self.renaming = renaming;
        self
    }

    /// Привязывает поле правки к живому вводу — тому же носителю, что у
    /// `Find` (`find.rs`): состояние живёт у зовущего, панель только
    /// рисует `Input` поверх него. Это отдельный факт от `renaming` — один
    /// говорит, идёт ли правка, другой — откуда берётся набранное; держать
    /// их двумя разными полями, а не выводить одно из другого, потому что
    /// правка без привязанного поля тоже законна (откат к прежнему имени,
    /// см. `accepted_name`). Без зова поле при правке остаётся статичным
    /// показом прежнего имени, как было до этой ручки.
    pub fn name_field(mut self, state: &Entity<InputState>) -> Self {
        self.name_field = Some(state.clone());
        self
    }

    /// Значок правки показывается там, где правка вообще возможна — не там,
    /// где мышь прямо сейчас. Место под него занято всегда (пока заданы ОБЕ
    /// ручки — `on_rename_start`, чей клик сам карандаш и зовёт, и
    /// `on_rename`, без которой принять правку нечем), скрытость — дело
    /// отрисовки, а не этой меры: иначе заголовок прыгал бы при каждом
    /// наведении. Одной `on_rename` мало: зовущий, поставивший только её,
    /// получил бы нарисованный, но мёртвый карандаш — тот самый дефект,
    /// ради которого `on_rename_start` и заведён.
    pub fn shows_pencil(&self) -> bool {
        self.on_rename.is_some() && self.on_rename_start.is_some()
    }

    /// Одна мера на показ ВСЕХ выходов из панели — меню, крестика и
    /// возврата — и на пробу, что их нет во время правки. Выходов у панели
    /// три, не два: уйти через возврат так же легко потерять набранное
    /// молча, как через крестик. Мера одна нарочно, а не по двери: дверь,
    /// которая проверяется отдельным условием, рано или поздно забудется.
    pub fn shows_exits(&self) -> bool {
        !self.renaming
    }

    /// Подвал есть, когда в нём что-то будет. Возврат считается по мере
    /// выходов, а не по тому, настроен ли он: во время правки он снят, и
    /// панель с одним возвратом осталась бы с пустой полосой отступа
    /// вместо «подвала нет вовсе».
    pub fn shows_foot(&self) -> bool {
        self.action.is_some()
            || self.second.is_some()
            || (self.on_back.is_some() && self.shows_exits())
    }

    /// Отвечает, берёт ли панель клавишу на себя, и как.
    ///
    /// Вне правки панель не отвечает за `Esc` вовсе — он уже занят окном,
    /// которое прячет себя сам (`examples/gallery.rs`). Во время правки
    /// `Esc` значит отмену, а `Enter` — принятие; прочие клавиши панели не
    /// принадлежат.
    pub fn key(&self, k: Keystroke) -> KeyAnswer {
        if !self.renaming {
            return KeyAnswer::NotMine;
        }
        match k.key.as_str() {
            "escape" => KeyAnswer::Cancel,
            "enter" => KeyAnswer::Accept,
            _ => KeyAnswer::NotMine,
        }
    }
}

impl ParentElement for Panel {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Panel {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let has_foot = self.shows_foot();
        let renaming = self.renaming;
        let shows_pencil = self.shows_pencil();
        // **Панель, которую нельзя закрыть, запирает человека.** Крестик
        // рисуется только при `on_close` (с 0.6.1), и зовущий, не давший
        // его, получал панель поверх середины окна без единого выхода.
        //
        // Поймано на окне 1c-connect 24.12.2026, и поймано ВЛАДЕЛЬЦЕМ на
        // живом экране, а не пробой: панель легла поверх дерева соединений,
        // закрыть её было нечем, и переключение вкладок её не убирало.
        // Прежде я решил, что висячей панели закрываться незачем, — решение
        // было моё и неверное, и довод в пользу него из этого файла снят:
        // панель, которую человек видит, обязана иметь выход ВСЕГДА, как бы
        // она ни была положена. Разбор 25.12 нашёл это противоречие
        // отдельной находкой — два места ящика говорили об одном предмете
        // обратное.
        //
        // **Выходом считается любая из трёх дверей**, а не крестик
        // непременно: у формы ЗАВЕДЕНИЯ крестика нет по закону окна — её
        // выход это отказ («Отмена» рядом с «Создать»), и возврата там тоже
        // нет, возвращаться некуда.
        //
        // Первая редакция этого договора требовала именно `on_close` и была
        // слишком узкой: витрина упала на ней через четверть часа, как
        // только в неё поставили форму заведения. Разбор 25.12 предсказал
        // это ровно в таких словах — «мера не „есть ли `on_close`“, а
        // „можно ли эту панель закрыть“», — а я предсказание не дочитал до
        // дела. Витрина поймала за меня.
        //
        // Паника здесь того же рода, что у `Dialog` без `on_close` и у
        // `Chrome::standard` с погашенным разворотом: нарушен договор
        // зовущего, а это всегда ошибка, не мера данных.
        debug_assert!(
            self.on_close.is_some() || self.on_back.is_some() || self.second.is_some(),
            "у панели нет ни одного выхода: ни крестика (`on_close`), ни возврата (`on_back`), ни отказа (`second`). Она ляжет поверх середины окна, и уйти с неё будет нечем"
        );
        // Правку имени берут целиком. Без `name_field` заголовок выглядит
        // полем и не печатает; без `on_rename_cancel` из правки нет выхода —
        // а на время правки сняты все три двери (`shows_exits`), то есть
        // человек заперт. Тот же довод, что у крестика.
        debug_assert!(
            self.on_rename.is_none() || self.name_field.is_some(),
            "есть on_rename, но нет name_field: заголовок будет выглядеть полем и не станет печатать"
        );
        debug_assert!(
            !self.renaming || self.on_rename_cancel.is_some(),
            "правка имени идёт, а on_rename_cancel нет: на время правки сняты все выходы панели, и уйти человеку будет нечем"
        );
        let shows_exits = self.shows_exits();
        let on_rename = self.on_rename.clone();
        let on_rename_start = self.on_rename_start.clone();
        let on_rename_cancel = self.on_rename_cancel.clone();
        let name_field = self.name_field.clone();

        v_flex()
            .size_full()
            // Поля шире чертёжных 14/18/16: решение владельца 14 декабря,
            // панели не хватало воздуха по краям.
            .pt(px(18.))
            .px(px(22.))
            .pb(px(18.))
            .child(
                h_flex()
                    .w_full()
                    .gap_2()
                    .items_start()
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap(px(2.))
                            .child(
                                h_flex()
                                    .group("panel-title")
                                    .gap_2()
                                    .items_center()
                                    // Покой/наведение: имя и, если правка
                                    // вообще возможна, значок правки сразу
                                    // за ним — место под него занято
                                    // всегда, скрытость снимает наведение.
                                    .when(!renaming, |this| {
                                        this.child(
                                            div()
                                                .text_size(crate::theme::size::PANEL)
                                                .font_weight(crate::theme::weight::HEADING)
                                                .child(self.title.clone()),
                                        )
                                        .when(shows_pencil, |this| {
                                            let on_rename_start = on_rename_start.clone();
                                            this.child(
                                                div()
                                                    .opacity(0.)
                                                    .group_hover("panel-title", |s| s.opacity(1.))
                                                    .child(
                                                        crate::IconButton::bare(
                                                            "panel-rename",
                                                            "icons/pencil.svg",
                                                        )
                                                        .on_click(move |e, window, cx| {
                                                            if let Some(h) = &on_rename_start {
                                                                h(e, window, cx)
                                                            }
                                                        }),
                                                    ),
                                            )
                                        })
                                    })
                                    // Правка: поле вместо имени, ✓ и ✕
                                    // вместо значка правки.
                                    .when(renaming, |this| {
                                        let on_rename = on_rename.clone();
                                        let field_for_accept = name_field.clone();
                                        let title_for_accept = self.title.clone();
                                        this.child(
                                            // Поле правки жмётся первым —
                                            // так ✓ и ✕ остаются у края
                                            // панели, а не уезжают за
                                            // длинным именем.
                                            div()
                                                .flex_1()
                                                .min_w_0()
                                                .when_else(
                                                    name_field.is_some(),
                                                    |this| {
                                                        this.child(
                                                            Input::new(
                                                                name_field.as_ref().unwrap(),
                                                            )
                                                            .appearance(false)
                                                            .text_size(crate::theme::size::PANEL)
                                                            .font_weight(
                                                                crate::theme::weight::HEADING,
                                                            ),
                                                        )
                                                    },
                                                    |this| {
                                                        this.child(
                                                            div()
                                                                .text_size(
                                                                    crate::theme::size::PANEL,
                                                                )
                                                                .font_weight(
                                                                    crate::theme::weight::HEADING,
                                                                )
                                                                .child(self.title.clone()),
                                                        )
                                                    },
                                                ),
                                        )
                                        .child(crate::IconButton::bare(
                                            "panel-rename-accept",
                                            "icons/check.svg",
                                        )
                                        .on_click(move |_, window, cx| {
                                            if let Some(h) = &on_rename {
                                                let value = accepted_name(
                                                    field_for_accept.as_ref(),
                                                    &title_for_accept,
                                                    cx,
                                                );
                                                h(&value, window, cx)
                                            }
                                        }))
                                        .child(
                                            crate::IconButton::bare(
                                                "panel-rename-cancel",
                                                "icons/x.svg",
                                            )
                                            .on_click(move |e, window, cx| {
                                                if let Some(h) = &on_rename_cancel {
                                                    h(e, window, cx)
                                                }
                                            }),
                                        )
                                    }),
                            )
                            .when_some(self.crumb, |this, crumb| {
                                this.child(
                                    div()
                                        .text_size(crate::theme::size::NOTE)
                                        .text_color(t.muted_foreground)
                                        .child(crumb),
                                )
                            }),
                    )
                    .when_some(self.menu.filter(|_| shows_exits), |this, menu| {
                        this.child(menu)
                    })
                    // Крестик рисуется, ТОЛЬКО если зовущий дал ему дело.
                    // Прежде он стоял у всякой панели, а действие звалось
                    // лишь при `on_close` — то есть у панели, которую
                    // закрывать нечем, крестик был нарисован и мёртв.
                    // Кнопка, которая обещает действие и не делает его, хуже
                    // отсутствующей: человек жмёт её, ничего не происходит, и
                    // он считает сломанным окно, а не кнопку.
                    //
                    // Нашлось на окне 1c-connect 24.12.2026: там панель висит
                    // всегда (`PanelMode::Over`), закрывать её некуда, и
                    // `on_close` зовущий законно не задаёт.
                    .when_some(
                        self.on_close.filter(|_| shows_exits),
                        |this, on_close| {
                            this.child(
                                crate::IconButton::bare("panel-close", "icons/x.svg")
                                    .on_click(move |e, window, cx| on_close(e, window, cx)),
                            )
                        },
                    ),
            )
            .child(v_flex().flex_1().min_h_0().pt_3().children(self.children))
            .when(has_foot, |this| {
                this.child(
                    h_flex()
                        .w_full()
                        .pt(px(18.))
                        .gap_2()
                        .items_center()
                        // Возврат — такой же выход, как крестик и меню: во
                        // время правки он снят той же мерой (`shows_exits`),
                        // иначе уйти с панели и потерять набранное молча
                        // можно было бы именно здесь.
                        .when_some(self.on_back.filter(|_| shows_exits), |this, handler| {
                            this.child(
                                crate::IconButton::bare("panel-back", "icons/arrow-left.svg")
                                    // Стрелка крупнее прочих: по ней возвращаются,
                                    // и промахиваться по ней не должны.
                                    .sized(px(33.), px(20.))
                                    .on_click(move |e, window, cx| handler(e, window, cx)),
                            )
                        })
                        .child(div().flex_1())
                        // Отказ стоит ЛЕВЕЕ главного действия и вплотную к
                        // нему: так пара читается одним решением, а не двумя
                        // кнопками по углам.
                        .when_some(self.second, |this, button| {
                            this.child(div().pr(px(8.)).child(button))
                        })
                        // Действие (например, «Сохранить») не выход из
                        // панели — оно относится к содержимому, а не к
                        // имени, и правка его не гасит.
                        .when_some(self.action, |this, button| this.child(button)),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // `Context::new` живёт на этом трейте (gpui сам назвал его в ошибке
    // компиляции — `AppContext`), а не на самом `Context`.
    use gpui::AppContext;

    #[test]
    fn the_pencil_appears_only_where_renaming_is_possible() {
        assert!(
            !Panel::new("Соединение 1").shows_pencil(),
            "без единой ручки правки панель карандаша не обещает — иначе он звал бы в никуда"
        );
        assert!(
            !Panel::new("Соединение 1")
                .on_rename(|_, _, _| {})
                .shows_pencil(),
            "одной on_rename мало — без on_rename_start карандаш нарисовался бы мёртвым"
        );
        assert!(
            !Panel::new("Соединение 1")
                .on_rename_start(|_, _, _| {})
                .shows_pencil(),
            "одной on_rename_start мало — без on_rename принять правку нечем"
        );
        assert!(
            Panel::new("Соединение 1")
                .on_rename(|_, _, _| {})
                .on_rename_start(|_, _, _| {})
                .shows_pencil(),
            "обе ручки на месте — карандаш обязан рисоваться, иначе правка имени \
             недостижима с мыши вовсе, остаются только клавиши, о которых на экране ничего не сказано"
        );
    }

    #[test]
    fn renaming_takes_every_way_out() {
        let p = Panel::new("Соединение 1").on_rename(|_, _, _| {}).renaming(true);
        assert!(
            !p.shows_exits(),
            "закрыть панель во время правки значит потерять правку молча"
        );
    }

    #[test]
    fn the_footer_goes_away_with_the_exits_but_an_action_holds_it() {
        let only_back = Panel::new("Соединение 1")
            .on_rename(|_, _, _| {})
            .on_back(|_, _, _| {})
            .renaming(true);
        assert!(
            !only_back.shows_foot(),
            "в подвале один возврат, и он снят правкой — рисовать осталось бы пустую полосу отступа"
        );

        let with_action = Panel::new("Соединение 1")
            .on_rename(|_, _, _| {})
            .on_back(|_, _, _| {})
            .action(crate::Button::new("save", "Сохранить"))
            .renaming(true);
        assert!(
            with_action.shows_foot(),
            "действие в подвале правкой не гасится — подвал остаётся"
        );
    }

    #[test]
    fn the_keys_answer_only_while_renaming() {
        let idle = Panel::new("Соединение 1").on_rename(|_, _, _| {});
        assert_eq!(
            idle.key(Keystroke::parse("escape").unwrap()),
            KeyAnswer::NotMine,
            "в покое Esc панели не принадлежит — окно прячет его сам"
        );
        let editing = idle.renaming(true);
        assert_eq!(
            editing.key(Keystroke::parse("escape").unwrap()),
            KeyAnswer::Cancel
        );
        assert_eq!(
            editing.key(Keystroke::parse("enter").unwrap()),
            KeyAnswer::Accept
        );
    }

    /// Поле — живой `Entity<InputState>` (тот же носитель, что у `Find`),
    /// и это требует настоящего окна: `InputState::new` берёт `&mut
    /// Window`. Контекст тот же, что уже заведён для проб темы
    /// (`theme.rs`, `#[gpui::test]`/`TestAppContext`), только с окном —
    /// `cx.add_window_view`, как в собственных пробах `gpui-component`
    /// (`input.rs`, `test_on_paste_builder`). Зовёт ту же `accepted_name`,
    /// что и `render` — не параллельную копию того же решения.
    #[gpui::test]
    fn renaming_sends_what_the_field_holds_not_the_old_name(cx: &mut gpui::TestAppContext) {
        struct Probe;
        impl gpui::Render for Probe {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
            }
        }

        cx.update(gpui_component::init);
        let _ = cx.add_window_view(|window, cx| {
            let field = cx.new(|cx| InputState::new(window, cx).default_value("Новое имя"));
            let title: SharedString = "Соединение 1".into();

            assert_eq!(
                accepted_name(Some(&field), &title, cx),
                SharedString::from("Новое имя"),
                "поле привязано — уйдёт набранное, а не прежнее имя"
            );
            assert_eq!(
                accepted_name(None, &title, cx),
                title,
                "поле не привязано — откат к прежнему имени"
            );

            Probe
        });
    }
}
