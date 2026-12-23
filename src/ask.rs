//! Важный вопрос: экран на всё окно.
//!
//! Закон экрана — `interface-blocks.md`, «Экран запроса разрешения»
//! (решения владельца 8.12 и 10.12.2026). Орган держит его правила, а не
//! макет:
//!
//! - вид на всё окно: вкладок и списка за ним нет, пока не ответили;
//! - меню прочих действий нет — здесь только развилка, да или нет;
//! - красной кнопки нет: отказ — не беда;
//! - вопрос ровно ОДИН. Пришедший следом называется строкой внутри первого,
//!   а спрашивается после ответа на него ([`Ask::queue_line`]);
//! - срок на экране — срок заявки, не двери.
//!
//! # Раскладка называет предметы, направление несёт стрелка
//!
//! В колонках стоят существительные — «агентский клиент», «агенты» — а не
//! рассказ о движении: «оттуда», «туда пойдут» в окне запрещены тем же
//! законом. Направление стрелки — СВОЙ факт, а не вывод из предмета колонки:
//! закон (`interface-blocks.md`, «Экран запроса разрешения») говорит, что
//! стрелка смотрит на колонку с базой и «в паре „база на том компьютере“
//! разворачивается влево — второго способа сказать направление на экране
//! нет». Направление и предмет стороны ([`Side::thing`]) — два разных факта,
//! и закон держит их раздельно нарочно, поэтому [`Toward`] называет именно
//! сторону экрана (`Left`/`Right`), куда смотрит стрелка, а не роль, которая
//! там стоит, и не порядок, в котором стороны переданы: разбирать текст
//! стороны или считать её первой/второй, чтобы угадать направление, значило
//! бы завести вторую меру факта, который зовущий и так знает сам.
//!
//! # Имя компьютера и самоназвание — один факт на два решения
//!
//! [`Side::who`] несёт ровно один факт — известно ли, что эта сторона стоит
//! на ДРУГОМ компьютере (решение владельца 10.12.2026). Для стороны канала
//! это известно, для агентского клиента, пришедшего по адресу, — нет. Из
//! этого факта следуют оба решения разом, а не два факта порознь:
//!
//! - подпись колонки (`who.is_some()` — «Тот компьютер» / «Этот компьютер»;
//!   неизвестно — подписи нет вовсе, зазора под неё тоже нет);
//! - слова о [`Side::said_name`], которого сторона не прислала: компьютер
//!   известен — это настоящая безымянность, и говорится прямыми словами
//!   («Компьютер без имени»); компьютер неизвестен — словам взяться
//!   неоткуда, и строки нет вовсе («Безымянному имени не сочиняют», решение
//!   владельца 10.12.2026).
//!
//! Одно поле на оба решения — не два факта в одном носителе, а один факт
//! (`who.is_some()`), у которого два следствия.
//!
//! **Порядок строк в колонке — защита, а не вёрстка.** Отпечаток стоит ВЫШЕ
//! самоназвания: самоназвание сочиняет сама сторона, и строка вроде
//! `«Банк», отпечаток …0000»` дорисовала бы отпечаток, который невнимательный
//! прочтёт как наш. Отпечаток в `who` не входит и подделать его неоткуда:
//! `who` ставит не та сторона, а наш же канал.

use gpui::{
    div, prelude::FluentBuilder, px, App, ClickEvent, IntoElement, ParentElement, RenderOnce,
    SharedString, Styled, Window,
};
use gpui_component::{h_flex, v_flex, ActiveTheme, Icon};
use std::rc::Rc;

/// Строка о том, что следующий вопрос ждёт своей очереди.
///
/// Слов «второй», «третий» в ней нет нарочно: закон экрана называет только
/// то, что пришло СЛЕДОМ — остальные дождутся своей строки, когда до них
/// дойдёт черёд.
const QUEUE_LINE: &str =
    "Пока этот вопрос не решён, пришёл ещё один запрос. Он будет задан следом.";

/// Куда смотрит стрелка между колонками — собственный факт направления, а
/// не вывод из предмета сторон или их порядка (см. докстроку модуля). Закон
/// экрана требует стрелку, развёрнутую туда, где стоит база, и называет это
/// стороной экрана, а не ролью: стороны передаются через [`Ask::side`] в
/// том порядке, в котором физически стоят на экране (первой — левая, второй
/// — правая), а какая из них база, решает только текст [`Side::thing`] —
/// `Toward` об этом ничего не утверждает.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Toward {
    /// Стрелка смотрит на первую переданную (левую) сторону.
    Left,
    /// Стрелка смотрит на вторую переданную (правую) сторону.
    Right,
}

/// Одна сторона раскладки: компьютер и роль, которую он получит.
///
/// Поля открыты — приложение собирает сторону литералом структуры, своего
/// конструктора орган не даёт: собирать тут нечего, кроме перекладывания
/// значений.
#[derive(Debug, Clone)]
pub struct Side {
    /// «Тот компьютер» / «Этот компьютер» — только если это правда
    /// известно. См. докстроку модуля.
    pub who: Option<SharedString>,
    /// Отпечаток: проверенное, не сочинённое той стороной.
    pub print: SharedString,
    /// Самоназвание той стороны, если она его прислала.
    pub said_name: Option<SharedString>,
    /// Предмет: роль, которую сторона получит («агенты», «агентский
    /// клиент»).
    pub thing: SharedString,
}

impl Side {
    /// Строки колонки сверху вниз: отпечаток, затем то, что известно о
    /// имени (самоназвание в кавычках, прямые слова о безымянности или
    /// ничего), затем предмет.
    pub fn lines(&self) -> Vec<String> {
        let mut lines = vec![self.print.to_string()];
        match (&self.said_name, &self.who) {
            (Some(name), _) => lines.push(format!("«{name}»")),
            (None, Some(_)) => lines.push("Компьютер без имени".to_string()),
            (None, None) => {}
        }
        lines.push(self.thing.to_string());
        lines
    }
}

#[derive(IntoElement)]
pub struct Ask {
    said: SharedString,
    sides: Vec<Side>,
    toward: Option<Toward>,
    rights: Option<SharedString>,
    deadline: Option<SharedString>,
    queued: usize,
    on_deny: Option<crate::Handler>,
    on_allow: Option<crate::Handler>,
}

impl Ask {
    /// `said` — фраза о том, что произошло, официальным языком и безлично:
    /// имени запрашивающего протокол не несёт (закон экрана).
    pub fn new(said: impl Into<SharedString>) -> Self {
        Self {
            said: said.into(),
            sides: Vec::new(),
            toward: None,
            rights: None,
            deadline: None,
            queued: 0,
            on_deny: None,
            on_allow: None,
        }
    }

    /// Сторона раскладки. Зовётся дважды, в том порядке, в котором стороны
    /// физически стоят на экране — первой левую, второй правую. Какая из
    /// них база, а какая агенты, решает текст [`Side::thing`]: направление
    /// стрелки ([`Toward`]) с этим не связано.
    pub fn side(mut self, side: Side) -> Self {
        self.sides.push(side);
        self
    }

    /// Куда смотрит стрелка — налево, к первой переданной стороне, или
    /// направо, ко второй.
    pub fn toward(mut self, toward: Toward) -> Self {
        self.toward = Some(toward);
        self
    }

    /// Строка прав: что сможет делать запрашивающий после разрешения.
    pub fn rights(mut self, rights: impl Into<SharedString>) -> Self {
        self.rights = Some(rights.into());
        self
    }

    /// Срок ответа — срок ЗАЯВКИ, не двери. Тихая строка под правами.
    pub fn deadline(mut self, deadline: impl Into<SharedString>) -> Self {
        self.deadline = Some(deadline.into());
        self
    }

    /// Сколько вопросов пришло следом, пока этот не решён.
    pub fn queued(mut self, queued: usize) -> Self {
        self.queued = queued;
        self
    }

    /// Строка об ожидающем вопросе — ровно одна и без счёта (закон экрана:
    /// вопрос на экране один, следующий лишь называется).
    pub fn queue_line(&self) -> Option<SharedString> {
        (self.queued > 0).then(|| SharedString::from(QUEUE_LINE))
    }

    pub fn on_deny(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_deny = Some(Rc::new(handler));
        self
    }

    pub fn on_allow(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_allow = Some(Rc::new(handler));
        self
    }
}

/// Значок стрелки в сторону, названную [`Toward`].
fn arrow_icon(toward: Toward) -> &'static str {
    match toward {
        Toward::Left => "icons/arrow-left.svg",
        Toward::Right => "icons/arrow-right.svg",
    }
}

/// Колонка одной стороны: надпись компьютера (если известна), затем строки
/// [`Side::lines`] — отпечаток моноширинным, предмет — последней строкой,
/// крупнее прочих.
fn column(side: &Side, cx: &App) -> impl IntoElement {
    let t = cx.theme();
    let lines = side.lines();
    let last = lines.len().saturating_sub(1);

    v_flex()
        .items_center()
        .gap(px(4.))
        .when_some(side.who.clone(), |this, who| {
            this.child(
                div()
                    .text_size(crate::theme::size::LABEL)
                    .text_color(t.muted_foreground)
                    .child(who),
            )
        })
        .children(lines.into_iter().enumerate().map(|(i, line)| {
            let line = SharedString::from(line);
            if i == 0 {
                div()
                    .font_family(crate::theme::MONO)
                    .text_size(crate::theme::size::KV)
                    .text_color(t.muted_foreground)
                    .child(line)
            } else if i == last {
                div()
                    .text_size(crate::theme::size::TITLE)
                    .font_weight(crate::theme::weight::HEADING)
                    .child(line)
            } else {
                div().text_size(crate::theme::size::NOTE).child(line)
            }
        }))
}

impl RenderOnce for Ask {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = cx.theme();
        let queue_line = self.queue_line();
        let mut sides = self.sides.iter();
        let left = sides.next();
        let right = sides.next();
        let on_deny = self.on_deny.clone();
        let on_allow = self.on_allow.clone();

        v_flex()
            .size_full()
            .items_center()
            .justify_center()
            .gap(px(28.))
            .px(px(48.))
            .py(px(40.))
            .child(
                div()
                    .text_size(crate::theme::size::SECTION)
                    .font_weight(crate::theme::weight::HEADING)
                    .child(self.said),
            )
            .when_some(queue_line, |this, line| {
                this.child(
                    div()
                        .text_size(crate::theme::size::NOTE)
                        .text_color(t.muted_foreground)
                        .child(line),
                )
            })
            .child(
                h_flex()
                    .items_start()
                    .gap(px(32.))
                    .when_some(left, |this, side| this.child(column(side, cx)))
                    .when_some(
                        self.toward.filter(|_| left.is_some() && right.is_some()),
                        |this, toward| {
                            this.child(
                                div()
                                    .pt(px(4.))
                                    .text_color(t.muted_foreground)
                                    .child(
                                        Icon::empty()
                                            .path(arrow_icon(toward))
                                            .size(crate::theme::height::GLYPH),
                                    ),
                            )
                        },
                    )
                    .when_some(right, |this, side| this.child(column(side, cx))),
            )
            .when_some(self.rights, |this, text| {
                this.child(div().text_size(crate::theme::size::ITEM).child(text))
            })
            .when_some(self.deadline, |this, text| {
                this.child(
                    div()
                        .text_size(crate::theme::size::NOTE)
                        .text_color(t.muted_foreground)
                        .child(text),
                )
            })
            .child(
                h_flex()
                    .gap(px(12.))
                    .child(
                        crate::Button::new("ask-deny", "Отклонить").when_some(
                            on_deny,
                            |this, handler| {
                                this.on_click(move |e, window, cx| handler(e, window, cx))
                            },
                        ),
                    )
                    .child(crate::Button::new("ask-allow", "Разрешить").primary().when_some(
                        on_allow,
                        |this, handler| this.on_click(move |e, window, cx| handler(e, window, cx)),
                    )),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_print_stands_above_the_self_name() {
        let lines = Side {
            who: Some("Тот компьютер".into()),
            print: "7f3a c91b".into(),
            said_name: Some("Ноутбук Петрова".into()),
            thing: "Агенты".into(),
        }
        .lines();
        assert_eq!(
            lines[0], "7f3a c91b",
            "проверенное выше сочинённого — это защита, а не вёрстка"
        );
        assert_eq!(lines[1], "«Ноутбук Петрова»", "самоназвание в кавычках");
    }

    #[test]
    fn a_second_request_is_a_line_not_a_second_screen() {
        let a = Ask::new("Запрашивается разрешение").queued(1);
        assert_eq!(
            a.queue_line().as_deref(),
            Some("Пока этот вопрос не решён, пришёл ещё один запрос. Он будет задан следом.")
        );
        assert!(
            Ask::new("Запрашивается разрешение").queue_line().is_none(),
            "очереди нет — строки нет"
        );
    }

    #[test]
    fn an_unnamed_side_gets_no_invented_line() {
        let lines = Side {
            who: None,
            print: "b108 2ac7".into(),
            said_name: None,
            thing: "Агентский клиент".into(),
        }
        .lines();
        assert_eq!(
            lines,
            vec!["b108 2ac7".to_string(), "Агентский клиент".to_string()]
        );
    }

    /// Не моя подмена листа: закон экрана отдельно запрещает сочинять
    /// безымянность там, где компьютер и сам неизвестен («Безымянному
    /// имени не сочиняют», `interface-blocks.md`). Эта проба стережёт
    /// противоположный случай — компьютер известен, имени нет, — где
    /// прямые слова о безымянности как раз не выдумка, а факт.
    #[test]
    fn a_known_computer_without_a_name_gets_the_plain_words() {
        let lines = Side {
            who: Some("Тот компьютер".into()),
            print: "aaaa bbbb".into(),
            said_name: None,
            thing: "Агенты".into(),
        }
        .lines();
        assert_eq!(
            lines,
            vec![
                "aaaa bbbb".to_string(),
                "Компьютер без имени".to_string(),
                "Агенты".to_string()
            ],
            "компьютер известен — безымянность не выдумка, а факт"
        );
    }
}
