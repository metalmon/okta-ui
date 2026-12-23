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
//! # Факт и слово: `who` сообщает факт, орган говорит слово
//!
//! [`Side::who`] — не текст и не самоназвание. Это [`Computer`], разряд из
//! двух значений, которым зовущий сообщает ровно один факт — известно ли,
//! что эта сторона стоит на ДРУГОМ компьютере (решение владельца
//! 10.12.2026):
//!
//! - [`Computer::That`] — сторона канала: заведомо другой компьютер,
//!   «Тот компьютер»;
//! - [`Computer::This`] — подтверждено петлёй: та же машина, на которой
//!   стоит и сам [`Ask`], «Этот компьютер».
//!
//! **Слова экрана берёт словарь, а не зовущий.** «Тот компьютер» и «Этот
//! компьютер» выбирает сам орган ([`Computer::label`]) — это закон окна, не
//! вкус, и своего третьего слова, строчных букв или неправды зовущий
//! сказать не может: у него для этого нет канала, он передаёт факт, а не
//! готовую строку. Это и есть граница между [`Ask`] и любым другим
//! органом, которому нужно показать компьютер стороны (`crate::Dialog`
//! в их числе): кто ставит факт, а кто — слово экрана, не смешивается.
//! Орган получает факт и говорит сам; принёс готовые слова — принёс чужую
//! строку, а чужая строка, решающая, какие НАШИ слова показать, — то, что
//! закон запрещает дважды (ниже).
//!
//! Неизвестно, какой компьютер, — `who` `None`: подписи нет вовсе, зазора
//! под неё тоже нет. Из того же факта следует и другое решение — слова о
//! [`Side::said_name`], которого сторона не прислала: компьютер известен —
//! это настоящая безымянность, и говорится прямыми словами («Компьютер без
//! имени»); компьютер неизвестен — словам взяться неоткуда, и строки нет
//! вовсе («Безымянному имени не сочиняют», решение владельца 10.12.2026).
//! Одно поле на оба решения — не два факта в одном носителе, а один факт
//! (`who.is_some()`), у которого два следствия.
//!
//! **Порядок строк в колонке — защита, а не вёрстка.** Отпечаток стоит ВЫШЕ
//! самоназвания: самоназвание сочиняет сама сторона, и строка вроде
//! `«Банк», отпечаток …0000»` дорисовала бы отпечаток, который невнимательный
//! прочтёт как наш. Отпечаток в `who` не входит и подделать его неоткуда:
//! `who` ставит не та сторона, а наш же канал.
//!
//! # Самоназвание: глушится устройство, а не содержание
//!
//! Порядок строк защищает от одной подделки — чужого отпечатка, дорисованного
//! снизу, — но не от другой: перевода строки, который дорисует колонке целую
//! ЛИШНЮЮ строку, никаким порядком не остановить. Это защита другого рода, и
//! держит её [`Side::lines`] — единственное место, где чужой текст
//! становится строкой экрана ([`sanitize_said_name`]).
//!
//! Глушится то, что подделывает УСТРОЙСТВО строки (перенос, вереница
//! пробельных, невидимое форматирование, переворот письма) и её длина — а не
//! содержание. Кавычки, точки и любые видимые знаки остаются как есть: закон
//! (`interface-blocks.md`) оставляет их нарочно («чистка пропускает кавычки
//! и точки» — потому отпечаток и стоит выше), и чистка содержания обещала бы
//! защиту, которой не даёт: самоназвание остаётся чужими словами в любом
//! случае, кавычки вокруг него уже сказали это.
//!
//! **Счёт знаков — второй рубеж, не первый.** Предел в знаках
//! ([`MAX_SAID_NAME_CHARS`]) не мешает колонке самой разложить длинное имя
//! на НЕСКОЛЬКО видимых строк — перенос по словам включён по умолчанию, а
//! ширина у колонки своя. Первый рубеж — отрисовка: строка самоназвания
//! рисуется однострочно (`column`, `whitespace_nowrap` + `overflow_hidden` +
//! `text_ellipsis`), и только от того, что не остановит однострочность —
//! лишней длины внутри одной строки, — защищает счёт знаков.
//!
//! **Перечень невидимых знаков в [`is_line_device`] неполон, и это сказано
//! прямо, а не подразумевается.** Это не полный отбор по юникодовскому
//! разряду `Cf` (категория форматирующих знаков) — такой разбор завёл бы в
//! ящик зависимость с таблицами Юникода, а это решение владельца, не моё
//! (записано в журнал задачи как возможность). Защита, которая от полноты
//! этого перечня НЕ зависит, — те же два рубежа: порядок строк (отпечаток
//! выше самоназвания) и одна обрезанная, нерасползающаяся строка. Докстрока,
//! обещающая здесь полную чистку, была бы лгущей.
//!
//! **Чистка — ДО решения, какие слова показать, а не внутри него.** Имя из
//! одних глушимых знаков (десяток ZWSP, один мягкий перенос, вереница
//! пробелов) после [`sanitize_said_name`] пусто — и пустая строка здесь
//! значит то же, что пустой `Option`: сторона не прислала имени, хоть и
//! прислала какие-то байты. Решать это ветвлением ДО чистки значило бы
//! показать «„“» — пустые кавычки, которые человек прочтёт как «имя есть,
//! не прочиталось», — там, где закон дважды требует другого: «пустой
//! подписи тоже не бывает» и «безымянному имени не сочиняют» (обе цитаты —
//! `interface-blocks.md`). Пустое после чистки — это `None`, не менее.

use gpui::{
    div, prelude::FluentBuilder, px, App, ClickEvent, ElementId, IntoElement, ParentElement,
    Pixels, RenderOnce, SharedString, Styled, Window,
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

/// Ширина колонки стороны — отдельный факт самой колонки, собственное
/// число, не чертёжное. Обе колонки держат его одинаково (`column`),
/// независимо от того, есть ли в стороне самоназвание: ширина колонки — не
/// то же самое, что предел самоназвания ([`MAX_SAID_NAME_CHARS`]), и
/// выводить одно из другого значило бы завести вторую меру факта «где
/// кончается колонка».
const SIDE_COLUMN_MAX_WIDTH: Pixels = px(280.);

/// Предел самоназвания в знаках — ограничение СТОИМОСТИ разметки, а не мера
/// ширины колонки. Ширину держит отрисовка (`column`: `whitespace_nowrap` +
/// `overflow_hidden` + многоточие) — она режет по настоящей границе, и
/// только она имеет право сказать, сколько знаков видно. Число здесь
/// нарочно щедрое и не претендует на то, что влезет в колонку: оно лишь не
/// даёт отдать в раскладку имя в мегабайт, сколько бы его потом ни обрезала
/// отрисовка.
const MAX_SAID_NAME_CHARS: usize = 200;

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

/// Какой это компьютер — факт, а не слово экрана. См. докстроку модуля.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Computer {
    /// Сторона канала: заведомо другой компьютер.
    That,
    /// Подтверждено петлёй: та же машина, на которой стоит сам [`Ask`].
    This,
}

impl Computer {
    /// Слово экрана. Решает закон (`interface-blocks.md`), не зовущий: он
    /// сообщает факт, а слово выбирает орган (докстрока модуля).
    fn label(self) -> &'static str {
        match self {
            Computer::That => "Тот компьютер",
            Computer::This => "Этот компьютер",
        }
    }
}

/// Одна сторона раскладки: компьютер и роль, которую он получит.
///
/// Поля открыты — приложение собирает сторону литералом структуры, своего
/// конструктора орган не даёт: собирать тут нечего, кроме перекладывания
/// значений.
#[derive(Debug, Clone)]
pub struct Side {
    /// Какой это компьютер, если известно. См. докстроку модуля — факт,
    /// не слово экрана.
    pub who: Option<Computer>,
    /// Отпечаток: проверенное, не сочинённое той стороной.
    pub print: SharedString,
    /// Самоназвание той стороны, если она его прислала.
    pub said_name: Option<SharedString>,
    /// Предмет: роль, которую сторона получит («агенты», «агентский
    /// клиент»).
    pub thing: SharedString,
}

/// Знак, которым самоназвание подделывает УСТРОЙСТВО строки, а не её
/// содержание: перевод строки, разделители абзаца и строки, прочие
/// управляющие знаки, невидимое форматирование (включая невидимые
/// заполнители, мягкий перенос и межстрочную разметку, что умеет прятать
/// текст) и переворот письма (RLO и соседи). Видимые знаки — кавычки,
/// точки, буквы — сюда не входят: их глушить не дело этой защиты (см.
/// докстроку модуля).
///
/// **Перечень не полон** — это не отбор по юникодовскому разряду `Cf`
/// целиком, а названные разбором знаки. Защита от неполноты не зависит
/// (докстрока модуля): порядок строк и однострочность держат рубеж, даже
/// если сюда не попал какой-то знак того же рода.
fn is_line_device(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{2028}' | '\u{2029}' | '\u{00AD}' | '\u{061C}' | '\u{180E}' | '\u{3164}'
                | '\u{FEFF}' | '\u{FFA0}'
        )
        || ('\u{115F}'..='\u{1160}').contains(&c)
        || ('\u{200B}'..='\u{200F}').contains(&c)
        || ('\u{202A}'..='\u{202E}').contains(&c)
        || ('\u{2060}'..='\u{206F}').contains(&c)
        || ('\u{FFF9}'..='\u{FFFB}').contains(&c)
        || ('\u{E0000}'..='\u{E0FFF}').contains(&c)
}

/// Самоназвание, пригодное для одной строки экрана: без знаков, которые
/// подделывают устройство строки, без вереницы пробельных (тоже устройство:
/// растаскивает имя и выталкивает видимую часть за край — сводится к
/// одному пробелу) и без длины, которая растянет колонку в одну огромную
/// строку вместо нескольких подделанных. Содержание — кавычки, точки, сами
/// буквы — не трогает (докстрока модуля).
fn sanitize_said_name(name: &str) -> String {
    let cleaned: String = name.chars().filter(|c| !is_line_device(*c)).collect();
    let collapsed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    if collapsed.chars().count() <= MAX_SAID_NAME_CHARS {
        return collapsed;
    }
    let mut cut: String = collapsed.chars().take(MAX_SAID_NAME_CHARS).collect();
    cut.push('…');
    cut
}

impl Side {
    /// Строки колонки сверху вниз: отпечаток, затем то, что известно о
    /// имени (самоназвание в кавычках, прямые слова о безымянности или
    /// ничего), затем предмет. Самоназвание проходит [`sanitize_said_name`]
    /// до того, как попасть в кавычки — единственное место, где чужой текст
    /// становится строкой экрана, и ДО ветвления на «есть имя / нет имени»:
    /// имя из одних глушимых знаков после чистки пусто, и пустое здесь
    /// значит то же, что пустой `Option` — сторона имени не прислала,
    /// сколько бы байт она ни отправила (докстрока модуля).
    pub fn lines(&self) -> Vec<String> {
        let mut lines = vec![self.print.to_string()];
        let said_name = self
            .said_name
            .as_deref()
            .map(sanitize_said_name)
            .filter(|name| !name.is_empty());
        match (said_name, self.who) {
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
    id: ElementId,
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
    /// `id` — личность ЗАЯВКИ, не экрана: вопрос на экране ровно один, а
    /// следующий встаёт на то же место теми же кнопками. Без своего `id` у
    /// кнопок остались бы постоянные опознаватели («ask-allow», «ask-deny»),
    /// и нажатие, начатое на первом вопросе, могло бы приземлиться на
    /// втором — тот же опознаватель, уже другая заявка. `said` — фраза о
    /// том, что произошло, официальным языком и безлично: имени
    /// запрашивающего протокол не несёт (закон экрана).
    pub fn new(id: impl Into<SharedString>, said: impl Into<SharedString>) -> Self {
        Self {
            id: ElementId::from(id.into()),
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
/// крупнее прочих. Средняя строка (самоназвание или «Компьютер без имени»)
/// рисуется ОДНОСТРОЧНО, с обрезкой многоточием: счёт знаков
/// ([`MAX_SAID_NAME_CHARS`]) — второй рубеж, а не первый, перенос по словам
/// иначе разложил бы длинное самоназвание на несколько видимых строк в
/// обход предела (докстрока модуля).
fn column(side: &Side, cx: &App) -> impl IntoElement {
    let t = cx.theme();
    let lines = side.lines();
    let last = lines.len().saturating_sub(1);

    v_flex()
        .items_center()
        .max_w(SIDE_COLUMN_MAX_WIDTH)
        .gap(px(4.))
        .when_some(side.who.map(Computer::label), |this, who| {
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
                div()
                    .w(SIDE_COLUMN_MAX_WIDTH)
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .text_size(crate::theme::size::NOTE)
                    .child(line)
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
        let deny_id = ElementId::from((self.id.clone(), "deny"));
        let allow_id = ElementId::from((self.id.clone(), "allow"));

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
                        crate::Button::new(deny_id, "Отклонить").when_some(
                            on_deny,
                            |this, handler| {
                                this.on_click(move |e, window, cx| handler(e, window, cx))
                            },
                        ),
                    )
                    .child(crate::Button::new(allow_id, "Разрешить").primary().when_some(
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
            who: Some(Computer::That),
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
        let a = Ask::new("ask-1", "Запрашивается разрешение").queued(1);
        assert_eq!(
            a.queue_line().as_deref(),
            Some("Пока этот вопрос не решён, пришёл ещё один запрос. Он будет задан следом.")
        );
        assert!(
            Ask::new("ask-1", "Запрашивается разрешение")
                .queue_line()
                .is_none(),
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
            who: Some(Computer::That),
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

    /// Порядок строк защищает от чужого отпечатка снизу, но не от перевода
    /// строки — он дорисует колонке ЛИШНЮЮ строку, и порядок тут бессилен.
    #[test]
    fn a_newline_in_the_self_name_does_not_draw_an_extra_line() {
        let lines = Side {
            who: None,
            print: "0000 0000".into(),
            said_name: Some("Банк\nотпечаток …aaaa".into()),
            thing: "Агенты".into(),
        }
        .lines();
        assert_eq!(
            lines.len(),
            3,
            "перевод строки в самоназвании дорисовал бы колонке лишнюю строку"
        );
        assert_eq!(lines[1], "«Банкотпечаток …aaaa»", "перевод строки снят");
    }

    #[test]
    fn invisible_formatting_is_stripped_from_the_self_name() {
        let lines = Side {
            who: None,
            print: "0000 0000".into(),
            said_name: Some("Банк\u{200B}\u{200B}".into()),
            thing: "Агенты".into(),
        }
        .lines();
        assert_eq!(
            lines[1], "«Банк»",
            "невидимое форматирование (U+200B, ZWSP) ничего не рисует, но раздвигает знаки — щель, в которую можно незаметно вставить что угодно"
        );
    }

    #[test]
    fn a_right_to_left_override_is_stripped_from_the_self_name() {
        let lines = Side {
            who: None,
            print: "0000 0000".into(),
            said_name: Some("\u{202E}Банк".into()),
            thing: "Агенты".into(),
        }
        .lines();
        assert_eq!(
            lines[1], "«Банк»",
            "переворот письма (U+202E, RLO) меняет порядок, в котором читаются следующие знаки, — отпечаток или слово можно показать задом наперёд"
        );
    }

    #[test]
    fn an_overly_long_self_name_is_cut_with_an_ellipsis() {
        let long_name = "а".repeat(MAX_SAID_NAME_CHARS + 10);
        let lines = Side {
            who: None,
            print: "0000 0000".into(),
            said_name: Some(long_name.into()),
            thing: "Агенты".into(),
        }
        .lines();
        let inner = lines[1]
            .strip_prefix('«')
            .and_then(|s| s.strip_suffix('»'))
            .expect("значение обёрнуто в кавычки");
        assert_eq!(
            inner.chars().count(),
            MAX_SAID_NAME_CHARS + 1,
            "длинное самоназвание обязано быть обрезано до предела плюс многоточие"
        );
        assert!(
            inner.ends_with('…'),
            "обрезка обязана кончаться многоточием, а не оборванным знаком"
        );
    }

    /// Вереница пробельных — тоже устройство, не содержание: растаскивает
    /// имя и выталкивает видимую часть за край (докстрока модуля).
    #[test]
    fn a_run_of_spaces_in_the_self_name_is_collapsed_to_one() {
        let lines = Side {
            who: None,
            print: "0000 0000".into(),
            said_name: Some("Банк                                   Х".into()),
            thing: "Агенты".into(),
        }
        .lines();
        assert_eq!(
            lines[1], "«Банк Х»",
            "вереница пробельных растаскивает имя и выталкивает закрывающую кавычку за край колонки, читаемую вместе со строкой под ней"
        );
    }

    #[test]
    fn an_invisible_filler_is_stripped_from_the_self_name() {
        let lines = Side {
            who: None,
            print: "0000 0000".into(),
            said_name: Some("Банк\u{3164}\u{3164}".into()),
            thing: "Агенты".into(),
        }
        .lines();
        assert_eq!(
            lines[1], "«Банк»",
            "невидимый заполнитель (U+3164) не пробел по Юникоду и не сводится с ними — та же дыра, что вереница пробелов, но в обход её чистки"
        );
    }

    #[test]
    fn a_soft_hyphen_is_stripped_from_the_self_name() {
        let lines = Side {
            who: None,
            print: "0000 0000".into(),
            said_name: Some("Ба\u{00AD}нк".into()),
            thing: "Агенты".into(),
        }
        .lines();
        assert_eq!(
            lines[1], "«Банк»",
            "мягкий перенос (U+00AD) невидим, пока его не покажет точка переноса, — спрятанный в самоназвании знак, а не часть слова"
        );
    }

    /// U+FFF9–U+FFFB (межстрочная разметка) умеет прятать текст между
    /// анкером и терминатором — снятие самих трёх знаков разметки убирает
    /// это умение, а не прячет текст ещё раз.
    #[test]
    fn an_interlinear_annotation_mark_is_stripped_from_the_self_name() {
        let lines = Side {
            who: None,
            print: "0000 0000".into(),
            said_name: Some("Банк\u{FFF9}скрыто\u{FFFA}видно\u{FFFB}".into()),
            thing: "Агенты".into(),
        }
        .lines();
        assert_eq!(
            lines[1], "«Банкскрытовидно»",
            "межстрочная разметка (U+FFF9–U+FFFB) умеет прятать текст между анкером и терминатором — сняли разметку, не спрятанный ею текст"
        );
    }

    /// Критическая находка ревью: чистка должна быть ДО решения, какие
    /// слова показать, а не внутри него. Имя из одних глушимых знаков —
    /// та же безымянность, что полное её отсутствие, и известному
    /// компьютеру полагаются прямые слова, а не пустые кавычки.
    #[test]
    fn a_name_made_only_of_devices_reads_as_no_name_for_a_known_computer() {
        let lines = Side {
            who: Some(Computer::That),
            print: "0000 0000".into(),
            said_name: Some("\u{200B}\u{200B}\u{00AD}   ".into()),
            thing: "Агенты".into(),
        }
        .lines();
        assert_eq!(
            lines,
            vec![
                "0000 0000".to_string(),
                "Компьютер без имени".to_string(),
                "Агенты".to_string()
            ],
            "после чистки имя пусто — компьютер известен, это настоящая безымянность, а не пустые кавычки"
        );
    }

    /// Тот же пустой итог чистки, но компьютер НЕ известен: словам о
    /// безымянности взяться неоткуда («Безымянному имени не сочиняют»), и
    /// строки не будет вовсе — не только кавычек.
    #[test]
    fn a_name_made_only_of_devices_vanishes_for_an_unknown_computer() {
        let lines = Side {
            who: None,
            print: "0000 0000".into(),
            said_name: Some("\u{200B}\u{200B}\u{00AD}   ".into()),
            thing: "Агенты".into(),
        }
        .lines();
        assert_eq!(
            lines,
            vec!["0000 0000".to_string(), "Агенты".to_string()],
            "компьютер неизвестен — выдумывать безымянность не из чего, строки нет вовсе"
        );
    }
}
