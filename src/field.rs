//! Поле ввода с подписью — то, из чего собирают форму.
//!
//! **Зачем орган.** Формы в ящике не было вовсе: витрина собирала подпись и
//! поле двумя своими частными функциями (`label`, `field`), и каждый, кто
//! смотрел на неё как на образец, переписывал их у себя. Окно 1c-connect так
//! и сделало — не по своеволию, а потому что брать было нечего. Нашлось
//! 25.12.2026, когда владелец спросил, почему форма нарисована заново.
//!
//! **Подпись стоит НАД полем** (закон окна, `interface-blocks.md`): слева от
//! поля она съедает ширину у значения, а в окне 680 точек значению ширины и
//! так мало.
//!
//! **У поля есть подложка в покое, и это не украшение.** Владелец увидел на
//! витрине 25.12.2026, что подсказка в пустом поле неотличима от набранного
//! значения. Первый мой заход был цветом — осветлить подсказку, — и он
//! провалился дважды: сторож контраста ящика не пустил (порог читаемости
//! оставляет между подсказкой и текстом почти ничего), а сторож палитры
//! пинает за всякую правку закреплённых чисел. Цветом эта беда не решается
//! вовсе.
//!
//! Решается устройством: у поля есть залитая коробка. Пустое поле читается
//! пустой коробкой с подсказкой внутри, заполненное — коробкой со значением.
//! Отличает их не оттенок знаков, а то, что коробка видна всегда.
//!
//! **Фокус говорит подчёркиванием, а не свечением рамки.** Рамка-свечение у
//! набора в этом окне чужая: она загорается и тянет взгляд к себе. Подчёрк
//! говорит «каретка здесь» и молчит в остальное время. Приём взят у витрины,
//! где он и был выверен, а не придуман заново.
//!
//! **Кнопка у поля — слитная, и это одна из двух законных форм** (закон окна:
//! либо значок вплотную справа от поля, либо кнопка во всю ширину отдельной
//! строкой; третьей нет). Витрина до 0.9.0 собирала третью — кнопку со
//! словом рядом с полем через зазор, — и собирала её в образце.

use gpui::{
    div, prelude::FluentBuilder, px, App, Entity, Focusable, IntoElement, ParentElement,
    PathPromptOptions, RenderOnce, SharedString, Styled, Window,
};
use gpui_component::{
    h_flex,
    input::{Input, InputState},
    v_flex, ActiveTheme,
};

/// Что выбирают: папку или файл.
///
/// **Выбор здесь МЕСТНЫЙ** — окно выбора открывает сама система, и видит она
/// только эту машину. Для пути на ДРУГОЙ машине (за ssh и тому подобным)
/// нужен свой диалог: там списка файлов у системы нет, его надо спрашивать по
/// связи и рисовать самим. Это отдельная работа, и когда она придёт, у `pick`
/// появится второй источник. Ось названа здесь нарочно, чтобы следующий не
/// счёл местный выбор единственно возможным и не прибил его намертво.
#[derive(Clone, Copy, PartialEq)]
pub enum Pick {
    /// Папка: путь проекта, каталог документов.
    Folder,
    /// Файл: ключ, файл учётных данных.
    File,
}

impl Pick {
    fn icon(self) -> &'static str {
        match self {
            Self::Folder => "icons/folder.svg",
            Self::File => "icons/file.svg",
        }
    }

    fn tip(self) -> &'static str {
        match self {
            Self::Folder => "Выбрать папку",
            Self::File => "Выбрать файл",
        }
    }

    fn options(self) -> PathPromptOptions {
        PathPromptOptions {
            files: self == Self::File,
            directories: self == Self::Folder,
            multiple: false,
            prompt: None,
        }
    }
}

#[derive(IntoElement)]
pub struct Field {
    label: SharedString,
    state: Option<Entity<InputState>>,
    /// Моноширинным — путь, ключ, число. Проза — обычным начертанием.
    mono: bool,
    /// Слитная кнопка справа от поля: «выбрать папку», «скопировать».
    action: Option<crate::IconButton>,
    /// Пароль: знаки скрыты, у поля свой глазок (его даёт набор).
    secret: bool,
    /// Поле держит не ввод, а другой орган — выбор из списка, переключатель
    /// рода, показанный путь. Подпись над ним та же самая.
    holding: Option<gpui::AnyElement>,
}

impl Field {
    pub fn new(label: impl Into<SharedString>, state: &Entity<InputState>) -> Self {
        Self {
            label: label.into(),
            state: Some(state.clone()),
            mono: false,
            action: None,
            secret: false,
            holding: None,
        }
    }

    /// Подпись над ЛЮБЫМ органом, а не только над вводом.
    ///
    /// Под подписью одинаково законно стоят выбор из списка, переключатель
    /// рода и путь, который показывают, а не правят. Своего носителя у
    /// подписи от этого не прибавляется: он один и тот же.
    pub fn holding(label: impl Into<SharedString>, inner: impl IntoElement) -> Self {
        Self {
            label: label.into(),
            state: None,
            mono: false,
            action: None,
            secret: false,
            holding: Some(inner.into_any_element()),
        }
    }

    /// Пароль: знаки скрыты. Глазок «показать» даёт сам набор.
    pub fn secret(mut self, secret: bool) -> Self {
        self.secret = secret;
        self
    }

    /// Моноширинное начертание: путь, ключ, порт. Для прозы не годится.
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// Выбрать путь окном выбора системы и вписать его СЮДА ЖЕ.
    ///
    /// Кнопку, подсказку, открытие окна и запись ответа держит орган: это
    /// стандартный жест, и переписывать его каждому зовущему незачем — ровно
    /// тем же доводом, которым заведено само поле. Отказ человека ничего не
    /// меняет.
    ///
    /// Нужна своя проверка пути перед записью или своё действие вместо
    /// выбора — берите [`Field::action`]: две двери, простая по умолчанию.
    pub fn pick(mut self, kind: Pick) -> Self {
        let state = self
            .state
            .clone()
            .expect("`pick` ставится на поле ввода, а не на `Field::holding`");
        // Имя кнопки — от ПОДПИСИ поля, а не постоянное: два поля с выбором
        // в одном окне давали два одинаковых имени, и мышь доставалась не
        // тому. Выделение текста в таком поле переставало работать вовсе —
        // нашёл владелец 25.12.2026, пробуя выделить путь.
        let id = gpui::ElementId::from(gpui::SharedString::from(format!(
            "field-pick-{}",
            self.label
        )));
        self.action = Some(
            crate::IconButton::bare(id, kind.icon())
                .tooltip(kind.tip())
                .on_click(move |_, window, cx| {
                    let state = state.clone();
                    let answer = cx.prompt_for_paths(kind.options());
                    window
                        .spawn(cx, async move |cx| {
                            let Ok(Ok(Some(paths))) = answer.await else {
                                return;
                            };
                            let Some(path) = paths.into_iter().next() else {
                                return;
                            };
                            let _ = cx.update(|window, cx| {
                                state.update(cx, |s, cx| {
                                    s.set_value(path.display().to_string(), window, cx);
                                });
                            });
                        })
                        .detach();
                }),
        );
        self
    }

    /// Слитная кнопка справа — первая из двух законных форм кнопки у поля.
    ///
    /// Подсказка у неё обязательна: своего слова у значка нет, и кнопка со
    /// значком называется только подсказкой (см. [`crate::IconButton`]).
    pub fn action(mut self, action: crate::IconButton) -> Self {
        self.action = Some(action);
        self
    }
}

/// Меню по правой кнопке — своё, по-русски.
///
/// **Живёт здесь, а зовут отовсюду.** Поле — дом ввода в ящике, но ввод в
/// ящике не только у него: строка поиска ([`crate::Find`]) заводит своё. Один
/// носитель слов на все вводы: вторая копия разошлась бы с первой при первой
/// же правке.
///
/// **Почему своё, а не перевод чужого.** Набор зовёт нас с ПУСТЫМ меню
/// (`custom(NativeMenu::new(), …)` в `input.rs`), а свой перечень пунктов
/// держит закрытым (`enum NativeMenuItem` не вывезен). Значит отданное меню
/// нельзя ни прочесть, ни переписать — можно только собрать взамен. Слова у
/// набора идут через `t!("Input.Cut")` и тому подобные, а русского среди его
/// языков нет (en, zh-CN, zh-HK, zh-TW, it) и подложить его снаружи нельзя:
/// переводы вшиты в него при сборке.
///
/// **Дела берём его же.** `Cut`, `Copy`, `Paste`, `SelectAll` — те самые,
/// что шлёт набор; меняются только подписи и язык.
///
/// **Чего мы не можем:** гасить неподходящий пункт. Набор гасит «Вырезать» у
/// поля только для чтения и «Копировать» у пароля, но меру эту
/// (`context_menu_capabilities`) он наружу не отдаёт, а своей у нас нет —
/// у поля нет двери «только для чтения». Негодный пункт просто ничего не
/// делает. Появится у поля такая дверь — мера появится вместе с ней.
///
/// **Вид меню не наш и быть нашим не может.** Рисует его сама система
/// (`CreatePopupMenu` и `TrackPopupMenuEx` на Windows), оттуда и синева, и
/// тень, и скругление. Нужен наш вид — это значит рисовать своё меню вместо
/// системного, и тогда оно потеряет повадки системного.
pub(crate) fn russian_menu(menu: gpui_component::native_menu::NativeMenu) -> gpui_component::native_menu::NativeMenu {
    menu.menu("Вырезать", Box::new(gpui_component::input::Cut))
        .menu("Копировать", Box::new(gpui_component::input::Copy))
        .menu("Вставить", Box::new(gpui_component::input::Paste))
        .separator()
        .menu("Выделить всё", Box::new(gpui_component::input::SelectAll))
}

impl RenderOnce for Field {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        // Подчёркивание горит только у ПОЛЯ: у выбора из списка и у
        // переключателя свой знак фокуса, и второй под ними читался бы
        // подчёркнутой строкой.
        let focused = self
            .state
            .as_ref()
            .is_some_and(|s| s.read(cx).focus_handle(cx).is_focused(window));
        let secret = self.secret;

        v_flex()
            .w_full()
            .child(
                div()
                    .pb(px(4.))
                    .text_size(crate::theme::size::LABEL)
                    .text_color(crate::theme::caption(cx))
                    .child(self.label),
            )
            .map(|this| match (self.holding, self.state) {
                (Some(inner), _) => this.child(inner),
                (None, Some(state)) => this.child(
                    h_flex()
                        .w_full()
                        .items_center()
                        // Коробка в покое: см. докстроку модуля — ею пустое
                        // поле отличается от заполненного, а не оттенком.
                        .bg(t.group_box)
                        .rounded(t.radius)
                        .px(px(10.))
                        .h(crate::theme::height::CONTROL)
                        // Поле и его кнопка — одна коробка: подчёркивание
                        // идёт под обоими, иначе кнопка выглядит отдельным
                        // предметом, прилепленным сбоку.
                        .border_b_2()
                        .border_color(if focused {
                            t.ring
                        } else {
                            gpui::transparent_white()
                        })
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                // **Значение красим в полную силу, явно.**
                                // Поле набора своего цвета тексту не ставит
                                // — берёт у родителя, — а подсказку красит
                                // приглушённым само. Значит в приглушённом
                                // окружении значение приходило тем же тоном,
                                // что подсказка, и они сходились. Нашёл
                                // владелец 25.12.2026, дважды.
                                .text_color(t.foreground)
                                .when(self.mono, |this| this.font_family(crate::theme::MONO))
                                .child(
                                    Input::new(&state)
                                        .appearance(false)
                                        // Меню по правой кнопке — своё и
                                        // по-русски: см. `russian_menu`.
                                        .context_menu(|menu, _, _| russian_menu(menu))
                                        .when(secret, |this| {
                                        this.content_type(
                                            gpui_component::input::InputContentType::Password,
                                        )
                                    }),
                                ),
                        )
                        .children(self.action),
                ),
                (None, None) => this,
            })
    }
}
