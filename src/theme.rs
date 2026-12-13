//! Вид: палитра, кегли, отступы.
//!
//! Перенесено из `mock-ui.css` — чертежей, по которым спорили о словах и строе.
//! Числа оттуда, а не подобранные заново: если тема разойдётся с чертежом,
//! спорить придётся дважды.
//!
//! Ставится поверх темы gpui-component, после его `init`. Заполняются не все
//! поля набора, а те, по которым рисуют наши органы и его рейка: остальное
//! остаётся его умолчанием и всплывёт, когда понадобится.

use gpui::{px, rgb, App, Hsla, Pixels, Rgba};
use gpui_component::Theme;
use std::borrow::Cow;

/// Бумажная подложка. Тёплая, не белая: окно смотрят по RDP часами.
pub const BG: u32 = 0xf5f2ee;
/// Карточка и панель — на тон светлее подложки.
pub const CARD: u32 = 0xfaf8f5;
pub const PANEL: u32 = 0xfefdfb;
pub const MUTED: u32 = 0xf0ede6;
pub const ACCENT: u32 = 0xeeebe6;

/// Текст. Ступени держат 4,5:1 на всех трёх подложках — это проверено на
/// чертежах и записано там же: по RDP контраст теряется.
pub const FG: u32 = 0x262120;
pub const MUTED_FG: u32 = 0x655e56;
/// Подписи блоков. Своего поля в наборе нет, берут отсюда.
pub const DIM: u32 = 0x746d63;

pub const LINE: u32 = 0xe5dfd5;
pub const LINE_2: u32 = 0xeee9e1;
pub const PRIMARY: u32 = 0x393530;

pub const OK: u32 = 0x237a3f;
pub const WARN: u32 = 0x8f6210;
pub const BAD: u32 = 0x8f2f2f;
/// Работа идёт. В наборе ближайшее поле зовётся `info`, и занимаем его им:
/// синего «сведения» у нас нет, а янтарное «идёт» есть на каждом экране.
pub const BUSY: u32 = 0xf0a81e;

pub const SANS: &str = "Golos Text";
pub const MONO: &str = "JetBrains Mono";

fn c(hex: u32) -> Hsla {
    let rgba: Rgba = rgb(hex);
    rgba.into()
}

/// Шрифты везём с собой: на машине заказчика и на Астре их нет, а окно уезжает
/// программой. Оба переменные (`[wght]`), обе лицензии OFL 1.1 лежат рядом.
const GOLOS: &[u8] = include_bytes!("../fonts/GolosText.ttf");
const JETBRAINS: &[u8] = include_bytes!("../fonts/JetBrainsMono.ttf");

/// Кладёт вид на тему набора. Звать после `gpui_component::init`.
///
/// Отказ возвращается, а не печатается: у оконной программы на Windows консоли
/// нет, и `eprintln!` ушёл бы в никуда. Сказать человеку — дело вызывающего.
pub fn install(cx: &mut App) -> Result<(), String> {
    let shrifty = cx
        .text_system()
        .add_fonts(vec![Cow::Borrowed(GOLOS), Cow::Borrowed(JETBRAINS)])
        .map_err(|e| format!("шрифты не загружены, окно пойдёт системным: {e}"));

    // Через `update`, а не `global_mut`: он же приводит в согласие смысловые
    // метки и основу набора (`sync_base`) и просит перерисовку. Мимо него
    // полосы прокрутки и текстовые виды остались бы на чужих умолчаниях, и
    // окно разошлось бы с чертежом молча.
    Theme::update(cx, |t| {
        t.font_family = SANS.into();
        t.mono_font_family = MONO.into();
        t.font_size = px(14.);
        t.mono_font_size = px(12.5);
        t.radius = px(4.);
        t.radius_lg = px(8.);

        let k = &mut t.colors;
        k.background = c(BG);
        k.foreground = c(FG);
        k.muted = c(MUTED);
        k.muted_foreground = c(MUTED_FG);
        k.accent = c(ACCENT);
        k.accent_foreground = c(FG);
        k.border = c(LINE);

        // Рейка светлее работы: в чертеже у неё подложка панели, не подложка окна.
        k.sidebar = c(PANEL);
        k.sidebar_foreground = c(FG);
        k.sidebar_border = c(LINE);
        k.sidebar_accent = c(ACCENT);
        k.sidebar_accent_foreground = c(FG);

        k.popover = c(PANEL);
        k.popover_foreground = c(FG);
        k.title_bar = c(BG);
        k.title_bar_border = c(LINE_2);

        k.success = c(OK);
        k.warning = c(WARN);
        k.danger = c(BAD);
        k.info = c(BUSY);

        k.primary = c(PRIMARY);
        k.primary_foreground = c(CARD);
        k.list = c(PANEL);
        k.list_hover = c(ACCENT);
        k.input = c(PANEL);
    });

    shrifty
}

/// Кегли чертежа (`spec-tokens.md`). Органы берут их отсюда и нигде не
/// подбирают похожее: первый заход я рисовал по памяти, и вышло чужое лицо.
pub mod size {
    use super::px;
    use gpui::Pixels;

    /// Заголовок раздела.
    pub const SECTION: Pixels = px(24.);
    /// Заголовок панели просмотра.
    pub const PANEL: Pixels = px(17.);
    /// Заголовок чипа и строки дерева.
    pub const TITLE: Pixels = px(14.);
    /// Пункт рейки, кнопка, строка дерева.
    pub const ITEM: Pixels = px(13.5);
    /// Имя в паре «имя — значение».
    pub const KV: Pixels = px(13.);
    /// Отметка чипа.
    pub const MARK: Pixels = px(13.);
    /// Подзаголовок, подсказка, значение пары.
    pub const NOTE: Pixels = px(12.5);
    /// Подпись блока и группа рейки.
    pub const LABEL: Pixels = px(12.);
}

/// Насыщенность по чертежу: 600 — заголовки, 500 — имена, остальное 400.
pub mod weight {
    use gpui::FontWeight;

    pub const HEADING: FontWeight = FontWeight::SEMIBOLD;
    pub const NAME: FontWeight = FontWeight::MEDIUM;
}

/// Рост органов: кнопка и поле — 33, отметка и стрелка — 16.
pub mod height {
    use super::px;
    use gpui::Pixels;

    pub const CONTROL: Pixels = px(33.);
    /// Сам значок.
    pub const GLYPH: Pixels = px(16.);
    /// Коробка под значок у правого края строки. Одна и та же у стрелки чипа и
    /// у кнопки шапки: в коробках разной ширины их середины не совпадают, и
    /// правый край разъезжается на несколько пикселей.
    pub const GLYPH_BOX: Pixels = px(26.);
}

/// Рамка окна и выбранного чипа — своего поля в наборе нет.
pub const STRONG: u32 = 0xbfb4a3;
