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
//! **Открытая спрятанная вкладка СТОИТ В ПОЛОСЕ** (решение владельца
//! 24.12.2026). Пока она текущая, её видно рядом с важными и она подсвечена;
//! ушли с неё — спряталась обратно. Довод: полоса отвечает на вопрос «где я и
//! куда можно», и полоса, которая молчит о том, где человек сейчас, лжёт
//! умолчанием. Цена названа и принята: ширина полосы меняется при входе и
//! выходе.
//!
//! **В меню её при этом нет.** Пока вкладка стоит в полосе, бутерброд говорит
//! «что ещё», а не повторяет то, что и так видно: одно и то же место за раз
//! одно.
//!
//! Номер, который орган отдаёт наружу, — это место вкладки в том порядке, в
//! каком их дали. Он не зависит от того, где вкладка нарисована сейчас, и
//! потому зовущему не надо пересчитывать ничего при переходах.

use gpui::{
    div, prelude::FluentBuilder, px, App, ElementId, InteractiveElement, IntoElement,
    MouseButton, ParentElement, RenderOnce, SharedString, Styled, Window,
};
use gpui_component::{h_flex, tab::TabBar, ActiveTheme};
use std::rc::Rc;

/// `crate::Handler` сюда не годится — он под `&ClickEvent`, а вкладкам нужно
/// отдать номер. Свой алиас, как у свича в `chip.rs`.
type SelectHandler = Rc<dyn Fn(&usize, &mut Window, &mut App)>;

struct Item {
    label: SharedString,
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
            hidden: false,
        });
        self
    }

    /// Прочая вкладка: живёт под бутербродом, а в полосу выходит, пока она
    /// текущая.
    pub fn more(mut self, label: impl Into<SharedString>) -> Self {
        self.items.push(Item {
            label: label.into(),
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

    /// Что стоит в полосе: важные, а между ними — текущая спрятанная, на
    /// своём месте в общем порядке.
    ///
    /// Отдаёт МЕСТА в исходном порядке, а не подписи: по ним зовущий и узнаёт,
    /// что выбрали, и ему не нужно знать, где вкладка нарисована.
    pub fn strip(&self) -> Vec<usize> {
        self.items
            .iter()
            .enumerate()
            .filter(|(i, item)| !item.hidden || *i == self.current)
            .map(|(i, _)| i)
            .collect()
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
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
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
            // рука уводит окно. Кнопки ящика гасят нажатие у себя сами
            // (`IconButton`), а вкладки набора за себя постоять не могут.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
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
            .when(!under_more.is_empty(), |this| {
                let mut menu = crate::Menu::new(more_id).width(px(220.));
                for at in under_more {
                    let label = self.items[at].label.clone();
                    let handler = on_select.clone();
                    menu = menu.item(label, move |window, cx| {
                        if let Some(handler) = &handler {
                            handler(&at, window, cx);
                        }
                    });
                }
                this.child(div().text_color(t.muted_foreground).child(menu))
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
            .more("Инструменты")
            .more("Журнал")
            .more("Настройки")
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
    fn the_tab_that_stands_in_the_strip_leaves_the_menu() {
        let t = five().current(3);
        assert_eq!(
            t.under_more(),
            vec![2, 4],
            "бутерброд говорит «что ещё», а не повторяет видимое: одно и то же место за раз одно"
        );
    }

    #[test]
    fn the_hidden_tab_keeps_its_place_in_the_order() {
        let t = five().current(2);
        assert_eq!(
            t.strip(),
            vec![0, 1, 2],
            "вкладка выходит в полосу на своё место в общем порядке, а не в конец: порядок разделов человек помнит"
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
