//! Выбор одного из нескольких: коробка со значением и список за ней.
//!
//! **Орган целиком, а не половина.** До 0.13.0 здесь была ТОЛЬКО коробка:
//! список за ней зовущий сшивал сам — заводил [`crate::Menu`], ставил коробку
//! ему спуском, считал «нынешний» у каждого пункта и вешал обработчик на
//! каждый. Поэтому витрина звала чужой `Select`, а окно 1c-connect завело
//! свой `field_select`: взять было нечего, был только вид. Нашлось
//! 25.12.2026, когда считали, чего в ящике нет.
//!
//! **Список рисует [`crate::Menu`].** У него уже есть всплывание, отметка
//! нынешнего и закрытие по выбору; второй такой же нам не нужен. Открытость
//! держит он же — коробка о ней не знает.
//!
//! **Невыбранное отличимо от выбранного** — тем же правилом, что у
//! [`crate::Field`]: подсказка приглушена, значение в полную силу. Иначе
//! «выберите площадку» читается как название площадки.
//!
//! В чертеже (`mock-ui.css`, `.sel`) коробка — это `select`: рост 33, поля
//! слева 10 и справа 30 под шеврон, рамка `line`, подложка карточки,
//! скругление 4, кегль 13,5. Шеврон приглушён и нажатий не ловит — нажимают
//! саму коробку.
//!
//! Отличие от кнопки: кнопка делает, а это показывает выбранное. Поэтому
//! подложка карточки, а не кнопки, и рамка тонкая.

use std::rc::Rc;

use gpui::{
    div, px, App, ElementId, Hsla, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window,
};
use gpui_component::{h_flex, ActiveTheme, Icon};

/// Наименьшая ширина коробки: из чертежа (`.grp .sel`), чтобы слово не
/// прыгало при смене выбранного.
const MIN_WIDTH: f32 = 210.;

type PickHandler = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

/// Выбор одного из нескольких.
///
/// Своего состояния не держит: что выбрано — знает приложение, орган только
/// рисует и отдаёт выбранное наружу.
#[derive(IntoElement)]
pub struct Sel {
    id: ElementId,
    items: Vec<SharedString>,
    /// Что выбрано — место в том порядке, в каком дали. `None` — не выбрано
    /// ничего, и в коробке стоит подсказка.
    current: Option<usize>,
    hint: SharedString,
    on_pick: Option<PickHandler>,
}

impl Sel {
    /// `items` — из чего выбирают, `current` — что выбрано сейчас.
    pub fn new(
        id: impl Into<ElementId>,
        items: impl IntoIterator<Item = impl Into<SharedString>>,
        current: Option<usize>,
    ) -> Self {
        let items: Vec<SharedString> = items.into_iter().map(Into::into).collect();
        debug_assert!(
            !items.is_empty(),
            "выбору нечего показать: список пуст. Пустой выбор — это не выбор, а сообщение «тут пока ничего нет»: скажите его словами"
        );
        debug_assert!(
            current.is_none() || current.is_some_and(|at| at < items.len()),
            "выбрано место {current:?}, а в списке {} — в коробке встанет подсказка, будто не выбрано ничего",
            items.len()
        );
        Self {
            id: id.into(),
            items,
            current,
            hint: "Не выбрано".into(),
            on_pick: None,
        }
    }

    /// Что стоит в коробке, пока не выбрано ничего. По умолчанию «Не
    /// выбрано»; своё слово нужно там, где человек ОБЯЗАН сделать выбор
    /// («Выберите площадку»), а не там, где пусто — это просто пусто.
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = hint.into();
        self
    }

    /// Выбрали пункт. Орган отдаёт его место в исходном порядке и своего
    /// состояния не меняет: новое положение ставит приложение.
    pub fn on_pick(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_pick = Some(Rc::new(handler));
        self
    }
}

/// Ширина коробки, измеренная на прошлом кадре.
///
/// **Зачем мерить.** Список за коробкой обязан быть ТОЙ ЖЕ ширины: список
/// уже своей коробки читается чужим предметом, случайно оказавшимся рядом, —
/// владелец снял это с экрана 25.12.2026 («чет стрёмный какой-то»). А ширина
/// коробки заранее неизвестна: она тянется по месту, которое дал родитель.
///
/// Набор ширины спуска всплывашке не сообщает (`PopoverState` её не несёт),
/// поэтому меряем сами: коробка кладёт свою ширину сюда, а список берёт её
/// на следующем кадре. Задержка в кадр ничего не стоит — список открывают
/// после того, как коробку хоть раз нарисовали.
fn measured(id: &ElementId, window: &mut Window, cx: &mut App) -> gpui::Entity<gpui::Pixels> {
    let key = ElementId::from(SharedString::from(format!("sel-width-{id}")));
    window.use_keyed_state(key, cx, |_, _| px(MIN_WIDTH))
}

impl RenderOnce for Sel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        debug_assert!(
            self.on_pick.is_some(),
            "выбор ничего не выбирает (`on_pick` не задан): список откроется, пункт нажмётся, и ничего не случится"
        );

        let box_ = match self.current.and_then(|at| self.items.get(at)) {
            Some(word) => SelBox::chosen(word.clone()),
            None => SelBox::empty(self.hint.clone()),
        };
        let current = self.current;
        let on_pick = self.on_pick;

        let width = measured(&self.id, window, cx);
        let mut menu = crate::Menu::new(self.id.clone())
            .width(*width.read(cx))
            .trigger(box_.measure_into(width));
        for (at, item) in self.items.into_iter().enumerate() {
            let on_pick = on_pick.clone();
            menu = menu.choice(item, Some(at) == current, move |window, cx| {
                if let Some(on_pick) = &on_pick {
                    on_pick(&at, window, cx);
                }
            });
        }
        menu
    }
}

/// Коробка со значением и шевроном — спуск, за которым всплывает список.
///
/// Отдельным органом наружу не выходит: коробка без списка — это половина
/// выбора, ровно та, из-за которой [`Sel`] и переделан.
#[derive(IntoElement)]
struct SelBox {
    /// Куда класть измеренную ширину: см. [`measured`].
    width: Option<gpui::Entity<gpui::Pixels>>,
    word: SharedString,
    /// Стоит ли в коробке значение или подсказка. Мера одна: цвет слова
    /// выводится отсюда, а не приходит рядом.
    chosen: bool,
    /// Открыт ли список за коробкой. Ставит сам [`crate::Menu`]: коробка об
    /// этом не знает и знать не должна.
    open: bool,
}

impl SelBox {
    /// Мерить себя и класть ширину сюда — чтобы список за коробкой встал
    /// той же ширины.
    fn measure_into(mut self, width: gpui::Entity<gpui::Pixels>) -> Self {
        self.width = Some(width);
        self
    }

    fn chosen(word: SharedString) -> Self {
        Self {
            width: None,
            word,
            chosen: true,
            open: false,
        }
    }

    fn empty(hint: SharedString) -> Self {
        Self {
            width: None,
            word: hint,
            chosen: false,
            open: false,
        }
    }
}

/// Пока список открыт, коробка держит рамку потемнее — иначе не видно, что
/// всплывшее принадлежит именно ей.
impl gpui_component::Selectable for SelBox {
    fn selected(mut self, selected: bool) -> Self {
        self.open = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.open
    }
}

impl RenderOnce for SelBox {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let dim: Hsla = crate::theme::caption(cx);

        h_flex()
            .relative()
            .h(crate::theme::height::CONTROL)
            .min_w(px(MIN_WIDTH))
            .pl(px(10.))
            .pr(px(11.))
            .gap_2()
            .items_center()
            .justify_between()
            .rounded(t.radius)
            .border_1()
            .border_color(if self.open { t.ring } else { t.border })
            .bg(t.group_box)
            .text_size(crate::theme::size::ITEM)
            // Подсказка приглушена, значение в полную силу — то же правило,
            // что у поля: иначе «выберите площадку» читается как название
            // площадки.
            .text_color(if self.chosen { t.foreground } else { dim })
            .child(div().flex_1().child(self.word))
            .child(
                Icon::empty()
                    .path("icons/chevron-down.svg")
                    .size(px(14.))
                    .text_color(dim),
            )
            // Коробка сообщает свою ширину — ею меряется список за ней (см.
            // `measured`). Холст ничего не рисует: он здесь мерная лента.
            .children(self.width.map(|width| {
                gpui::canvas(
                    move |bounds, _, cx| {
                        if *width.read(cx) != bounds.size.width {
                            width.update(cx, |w, cx| {
                                *w = bounds.size.width;
                                cx.notify();
                            });
                        }
                    },
                    |_, _, _, _| (),
                )
                .absolute()
                .size_full()
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "выбору нечего показать")]
    fn an_empty_choice_is_not_a_choice() {
        let _ = Sel::new("s", Vec::<SharedString>::new(), None);
    }

    #[cfg(debug_assertions)]
    #[test]
    #[should_panic(expected = "выбрано место Some(5), а в списке 2")]
    fn a_pick_outside_the_list_is_a_caller_mistake() {
        let _ = Sel::new("s", ["Один", "Два"], Some(5));
    }

    /// Ничего не выбрано — это законное положение, а не ошибка: так выглядит
    /// поле, в котором человеку ещё предстоит выбрать.
    #[test]
    fn nothing_chosen_is_allowed() {
        let sel = Sel::new("s", ["Один", "Два"], None);
        assert_eq!(sel.current, None);
        assert_eq!(sel.hint, SharedString::from("Не выбрано"));
    }
}
