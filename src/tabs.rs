//! Вкладки: важные в полосе, прочие под кнопкой со значком.
//!
//! Вкладок у окна бывает больше, чем влезает в полосу заголовка, и они не
//! равны по весу: в одни ходят постоянно, в другие — раз в месяц. Полоса
//! несёт важные, остальные уходят под кнопку со значком («бутерброд»), по
//! нажатию на которую их показывает меню.
//!
//! **Кто важен, решает ЗОВУЩИЙ, а не орган.** Это не замер ширины: что важно,
//! знает приложение. Орган получает список с пометкой «эта под бутерброд» и
//! рисует; мерить и решать за приложение — не его дело.
//!
//! **Открытая спрятанная вкладка СТОИТ В ПОЛОСЕ, ПОСЛЕДНЕЙ** (решения
//! владельца 24.12.2026). Пока она текущая, её видно за важными и она
//! подсвечена; ушли с неё — спряталась обратно. Довод первый: полоса отвечает
//! на вопрос «где я и куда можно», и полоса, которая молчит о том, где человек
//! сейчас, лжёт умолчанием. Довод второй, он и решил место: вкладка встаёт в
//! КОНЕЦ, а не на своё место в общем порядке, — иначе важные дёргались бы
//! вправо и влево при каждом заходе в спрятанную. Важные стоят неподвижно,
//! двигается только хвост.
//!
//! **В меню её при этом нет.** Пока вкладка стоит в полосе, бутерброд говорит
//! «что ещё», а не повторяет то, что и так видно: одно и то же место за раз
//! одно.
//!
//! **Бутерброд стоит ПЕРЕД вкладками** (решение владельца 24.12.2026) —
//! сразу за стрелками хода, у левого края полосы. Значок у него три
//! горизонтальные черты (`icons/menu.svg`), а не три точки: точки в этом ящике
//! значат «прочие действия над предметом» (`Menu` по умолчанию, ⋮ панели), и
//! занимать их вторым смыслом нельзя.
//!
//! Номер, который орган отдаёт наружу, — это место вкладки в том порядке, в
//! каком их дали. Он не зависит от того, где вкладка нарисована сейчас, и
//! потому зовущему не надо пересчитывать ничего при переходах.

use gpui::{
    prelude::FluentBuilder, px, App, ElementId, InteractiveElement, IntoElement, MouseButton,
    ParentElement, RenderOnce, SharedString, Styled, Window,
};
use gpui_component::{h_flex, tab::TabBar};
use std::rc::Rc;

/// `crate::Handler` сюда не годится — он под `&ClickEvent`, а вкладкам нужно
/// отдать номер. Свой алиас, как у свича в `chip.rs`.
type SelectHandler = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

struct Item {
    label: SharedString,
    /// Чем раздел занят — второй строкой в меню. Есть только у спрятанных: в
    /// полосе подписи не нужны, там имена на виду и привычны.
    note: Option<SharedString>,
    /// Под бутербродом ли вкладка. Ставит зовущий: см. докстроку модуля.
    hidden: bool,
}

#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    items: Vec<Item>,
    current: usize,
    on_select: Option<SelectHandler>,
}

impl Tabs {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            current: 0,
            on_select: None,
        }
    }

    /// Важная вкладка: стоит в полосе всегда.
    pub fn tab(mut self, label: impl Into<SharedString>) -> Self {
        self.items.push(Item {
            label: label.into(),
            note: None,
            hidden: false,
        });
        self
    }

    /// Прочая вкладка: живёт под бутербродом, а в полосу выходит, пока она
    /// текущая.
    ///
    /// Подпись обязательна, и это не придирка: под бутерброд уходят разделы,
    /// в которые ходят редко, и одного имени там мало. В полосе подписей нет
    /// — там имена на виду и привычны.
    pub fn more(
        mut self,
        label: impl Into<SharedString>,
        note: impl Into<SharedString>,
    ) -> Self {
        self.items.push(Item {
            label: label.into(),
            note: Some(note.into()),
            hidden: true,
        });
        self
    }

    /// Какая вкладка открыта — её место в том порядке, в каком их дали.
    /// Ставит зовущий: орган своего состояния не держит.
    pub fn current(mut self, current: usize) -> Self {
        self.current = current;
        self
    }

    /// Выбрали вкладку. Орган отдаёт её место в исходном порядке.
    pub fn on_select(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Что стоит в полосе: важные в своём порядке, а за ними — текущая
    /// спрятанная, если она открыта.
    ///
    /// Хвостом, а не на своём месте: иначе важные дёргались бы при каждом
    /// заходе в спрятанную вкладку.
    ///
    /// Отдаёт МЕСТА в исходном порядке, а не подписи: по ним зовущий и узнаёт,
    /// что выбрали, и ему не нужно знать, где вкладка нарисована.
    pub fn strip(&self) -> Vec<usize> {
        let mut strip: Vec<usize> = self
            .items
            .iter()
            .enumerate()
            .filter(|(_, item)| !item.hidden)
            .map(|(i, _)| i)
            .collect();
        if self.items.get(self.current).is_some_and(|item| item.hidden) {
            strip.push(self.current);
        }
        strip
    }

    /// Что под бутербродом: спрятанные, кроме той, что сейчас стоит в полосе.
    pub fn under_more(&self) -> Vec<usize> {
        self.items
            .iter()
            .enumerate()
            .filter(|(i, item)| item.hidden && *i != self.current)
            .map(|(i, _)| i)
            .collect()
    }
}

impl RenderOnce for Tabs {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let strip = self.strip();
        let under_more = self.under_more();
        // Место текущей вкладки СРЕДИ НАРИСОВАННЫХ — не то же, что её место в
        // исходном порядке: полоса показывает не всех. Считается оно здесь
        // один раз и из `strip`, а не вторым перебором.
        let selected = strip.iter().position(|i| *i == self.current).unwrap_or(0);
        let labels: Vec<SharedString> = strip.iter().map(|i| self.items[*i].label.clone()).collect();
        let on_select = self.on_select;
        let more_id = ElementId::from((self.id.clone(), "more"));

        h_flex()
            .items_center()
            .gap(px(4.))
            // Нажатие не уходит выше: полоса заголовка окна ставит «тащить
            // окно» на нажатие в любом своём месте и трогается с первым же
            // движением мыши. Без этого вкладку нажать нельзя — дрогнувшая
            // рука уводит окно. Кнопки ящика со своим нажатием гасят его
            // сами, а вкладки набора и триггер меню за себя постоять не
            // могут: за них это делает полоса.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .when(!under_more.is_empty(), |this| {
                let mut menu = crate::Menu::new(more_id.clone())
                    .width(px(220.))
                    .trigger(crate::IconButton::bare(
                        (more_id, "glyph"),
                        "icons/menu.svg",
                    ));
                for at in under_more {
                    let label = self.items[at].label.clone();
                    let note = self.items[at].note.clone().unwrap_or_default();
                    let handler = on_select.clone();
                    menu = menu.item_note(label, note, move |window, cx| {
                        if let Some(handler) = &handler {
                            handler(&at, window, cx);
                        }
                    });
                }
                this.child(menu)
            })
            .child({
                let strip_for_click = strip.clone();
                let handler = on_select.clone();
                TabBar::new(self.id)
                    .segmented()
                    .selected_index(selected)
                    .children(labels.into_iter().map(|l| gpui_component::tab::Tab::new().label(l)))
                    .on_click(move |i: &usize, window, cx| {
                        if let (Some(handler), Some(at)) = (&handler, strip_for_click.get(*i)) {
                            handler(at, window, cx);
                        }
                    })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn five() -> Tabs {
        Tabs::new("t")
            .tab("Связь")
            .tab("Разрешения")
            .more("Инструменты", "проверки и починка")
            .more("Журнал", "что происходило")
            .more("Настройки", "вид, комплект, прочее")
    }

    #[test]
    fn the_strip_carries_the_important_ones_while_the_rest_hide() {
        let t = five().current(0);
        assert_eq!(
            t.strip(),
            vec![0, 1],
            "важные стоят в полосе всегда, прочие под бутербродом: иначе полоса не влезает в заголовок"
        );
        assert_eq!(
            t.under_more(),
            vec![2, 3, 4],
            "прочие ждут под кнопкой: открыть их можно, а место они не занимают"
        );
    }

    #[test]
    fn the_open_hidden_tab_stands_in_the_strip() {
        let t = five().current(3);
        assert_eq!(
            t.strip(),
            vec![0, 1, 3],
            "полоса, молчащая о том, где человек сейчас, лжёт умолчанием: открытая спрятанная выходит в полосу"
        );
    }

    #[test]
    fn the_hidden_tab_comes_last_so_the_important_ones_stay_put() {
        assert_eq!(
            five().current(2).strip(),
            vec![0, 1, 2],
            "спрятанная встаёт хвостом, а не на своё место: иначе важные дёргались бы при каждом заходе в неё"
        );
        assert_eq!(
            five().current(4).strip(),
            vec![0, 1, 4],
            "и хвост один: за важными стоит ровно та спрятанная, что открыта"
        );
    }

    #[test]
    fn the_tab_that_stands_in_the_strip_leaves_the_menu() {
        let t = five().current(3);
        assert_eq!(
            t.under_more(),
            vec![2, 4],
            "бутерброд говорит «что ещё», а не повторяет видимое: одно и то же место за раз одно"
        );
    }

    #[test]
    fn without_hidden_tabs_there_is_no_sandwich_at_all() {
        let t = Tabs::new("t").tab("Связь").tab("Разрешения").current(1);
        assert!(
            t.under_more().is_empty(),
            "пустая кнопка обещала бы разделы, которых нет"
        );
    }
}
