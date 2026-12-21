//! Вид: палитра, кегли, отступы.
//!
//! Перенесено из `mock-ui.css` — чертежей, по которым спорили о словах и строе.
//! Числа оттуда, а не подобранные заново: если тема разойдётся с чертежом,
//! спорить придётся дважды.
//!
//! Ставится поверх темы gpui-component, после его `init`. Заполняются не все
//! поля набора, а те, по которым рисуют наши органы и его рейка: остальное
//! остаётся его умолчанием и всплывёт, когда понадобится.

use gpui::{px, rgb, App, Hsla, Rgba};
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
///
/// Притемнено против чертежа: 0x746d63 давал на приглушённой подложке 4,37:1
/// при кегле 12, то есть ниже нормы. Стало 5,0:1.
pub const DIM: u32 = 0x6b645a;

pub const LINE: u32 = 0xe5dfd5;
pub const LINE_2: u32 = 0xeee9e1;
pub const PRIMARY: u32 = 0x393530;

pub const OK: u32 = 0x237a3f;
pub const WARN: u32 = 0x8f6210;
pub const BAD: u32 = 0x8f2f2f;
/// Работа идёт. В наборе ближайшее поле зовётся `info`, и занимаем его им:
/// синего «сведения» у нас нет, а «идёт» есть на каждом экране.
///
/// Чертёжный янтарь 0xf0a81e давал на бумаге **1,82:1** — единственная
/// отметка, которая говорит «прямо сейчас», была единственной нечитаемой, а
/// по RDP пропадала совсем. Приглушён до 5,3:1; различает отметки знак
/// (`…` против `!`), а цвет остался оттенком.
pub const BUSY: u32 = 0x8a5a00;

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
        .map_err(|e| format!("шрифты не загружены, набор будет системным: {e}"));

    // Через `update`, а не `global_mut`: он же приводит в согласие смысловые
    // метки и основу набора (`sync_base`) и просит перерисовку. Мимо него
    // полосы прокрутки и текстовые виды остались бы на чужих умолчаниях, и
    // окно разошлось бы с чертежом молча.
    Theme::update(cx, |t| {
        t.font_family = SANS.into();
        t.mono_font_family = MONO.into();
        t.font_size = px(14.);
        t.mono_font_size = px(12.5);
        t.focus_ring = false;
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
        // Полосы под заголовком нет: подложка у него и у работы одна, и шов
        // между ними читался как лишняя линия поперёк окна. Разделяет их
        // рейка слева, а не черта сверху.
        k.title_bar_border = c(BG);

        k.success = c(OK);
        k.warning = c(WARN);
        k.danger = c(BAD);
        k.info = c(BUSY);

        // Фокус у нас говорит рамкой, а не свечением. У набора на это есть
        // свой выключатель: с `focus_ring = false` он не рисует нимб вокруг
        // органа, а подкрашивает его собственную рамку тем же `ring`.
        //
        // Класть в `ring` прозрачное нельзя: рамку он красит как
        // `ring.alpha(0.5)`, то есть **переписывает** прозрачность. Прозрачно-
        // белое становилось белым наполовину — тем самым свечением, от
        // которого уходили.
        k.ring = c(RING);
        k.primary = c(PRIMARY);
        k.primary_foreground = c(CARD);
        k.primary_hover = c(FG);
        k.primary_active = c(FG);
        k.list = c(PANEL);
        k.list_hover = c(ACCENT);
        k.list_active = c(ACCENT);
        k.list_active_border = c(LINE);
        k.list_even = c(PANEL);

        // Незаполненное поле темы остаётся на умолчании набора, а умолчание у
        // него синее — и всплывает там, где его не ждёшь: подпись выбранной
        // доли переключателя была синей. Заполняем все поля органов, которые
        // в окне встречаются, а не по одному после каждой находки.
        let clear = gpui::transparent_white();
        k.tab = clear;
        k.tab_bar = c(MUTED);
        k.tab_bar_segmented = c(MUTED);
        k.tab_active = c(PANEL);
        k.tab_foreground = c(MUTED_FG);
        k.tab_active_foreground = c(FG);

        k.link = c(FG);
        k.link_hover = c(FG);
        k.link_active = c(FG);
        k.selection = c(ACCENT);
        k.caret = c(FG);

        k.secondary = c(MUTED);
        k.secondary_foreground = c(FG);
        k.secondary_hover = c(ACCENT);
        k.secondary_active = c(ACCENT);

        // Роль под карточку: в наборе `card` нет вовсе (решение задачи 2).
        // Взяли `table` — она же простаивала (у нас нет его `Table`, мы
        // рисуем свои дерево, список, поток, панель поиска и код), и по
        // смыслу значит ровно то же: поверхность на тон светлее подложки.
        // `secondary` для этого не годится — она уже занята приглушённым
        // фоном (MUTED) тремя строками выше, слить роли значит сдвинуть вид.
        k.table = c(CARD);

        // Надпись на цветной заливке — бумагой, а не белым.
        k.danger_foreground = c(CARD);
        k.success_foreground = c(CARD);
        k.warning_foreground = c(CARD);
        k.info_foreground = c(CARD);
        k.danger_hover = c(BAD);
        k.danger_active = c(BAD);
        k.success_hover = c(OK);
        k.success_active = c(OK);
        k.warning_hover = c(WARN);
        k.warning_active = c(WARN);
        k.info_hover = c(BUSY);
        k.info_active = c(BUSY);

        k.progress_bar = c(FG);
        k.switch = c(MUTED);
        k.switch_thumb = c(PANEL);
        k.slider_bar = c(FG);
        k.slider_thumb = c(PANEL);
        k.skeleton = c(MUTED);

        k.group_box = c(CARD);
        k.group_box_foreground = c(FG);
        k.description_list_label = c(CARD);
        k.description_list_label_foreground = c(MUTED_FG);
        k.accordion = c(CARD);

        k.window_border = c(STRONG);
        k.drag_border = c(STRONG);
        k.drop_target = c(ACCENT);
        k.status_bar = c(BG);
        k.status_bar_border = c(LINE);

        k.scrollbar = clear;
        k.scrollbar_thumb = c(STRONG);
        k.scrollbar_thumb_hover = c(MUTED_FG);
        // `input` в этом наборе — цвет рамки поля, а не его подложки
        // (подложку он берёт от `background`). Светлое в нём давало белую
        // обводку вокруг каждого поля — на тёплой бумаге она светилась.
        k.input = c(LINE);
    });

    // Полоса прокрутки: тонкая и в поле, а не брусок поверх текста. Вид её
    // живёт в основе набора — в теме `gpui-component` только цвета, ширины
    // там нет. Ставим после `Theme::update`: он пересобирает основу целиком
    // (`sync_base`) и наш вид бы затёр.
    let base = gpui_base::Theme::global(cx);
    let scrollbar = gpui_base::ScrollbarTheme::new()
        .with_mode(base.scrollbar.mode())
        .with_motion(base.scrollbar.motion())
        .with_styles(
            gpui_base::ScrollbarStyles::default()
                // Дорожки нет вовсе: в тихом окне она лишняя линия.
                .track(|s| s.bg(gpui::transparent_white()))
                .track_hover(|s| s.bg(gpui::transparent_white()))
                .track_active(|s| s.bg(gpui::transparent_white()))
                .thumb(|s| s.bg(c(STRONG)).width(px(3.)).inset(px(6.)).radius(px(2.)))
                .thumb_hover(|s| s.bg(c(MUTED_FG)).width(px(5.)).inset(px(5.)).radius(px(2.)))
                .thumb_active(|s| s.bg(c(MUTED_FG)).width(px(5.)).inset(px(5.)).radius(px(2.))),
        );
    cx.set_global(gpui_base::Theme { scrollbar, ..base });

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

/// Поля от края окна. Правило одно на все четыре стороны: знак у края стоит
/// на одном и том же расстоянии от него, где бы он ни был — в шапке рейки, в
/// её подвале или в полосе заголовка. Разные поля читаются как перекос.
pub mod space {
    use super::px;
    use gpui::Pixels;

    /// Отступ коробки органа от края окна.
    pub const EDGE: Pixels = px(12.);

    /// Отступ для кнопок окна: их коробка 34, наша 30, и чтобы знаки встали
    /// на одном расстоянии от своих краёв, поле меньше ровно на разницу.
    pub const EDGE_WINDOW_CONTROLS: Pixels = px(10.);
}

/// Рост органов: кнопка и поле — 33, отметка и стрелка — 16.
pub mod height {
    use super::px;
    use gpui::Pixels;

    pub const CONTROL: Pixels = px(33.);
    /// Сам значок.
    pub const GLYPH: Pixels = px(16.);
    /// Полоса заголовка. Выше набора (34): в неё встают стрелки хода и
    /// кнопка сворачивания рейки, и им нужен воздух.
    pub const TITLE_BAR: Pixels = px(44.);
    /// Коробка под значок у правого края строки. Одна и та же у стрелки чипа и
    /// у кнопки шапки: в коробках разной ширины их середины не совпадают, и
    /// правый край разъезжается на несколько пикселей.
    ///
    /// Крупнее чертёжных 26: на 125 % это 32 физических пикселя, и по крестику
    /// панели перестают промахиваться. Значок внутри остался прежним.
    pub const GLYPH_BOX: Pixels = px(30.);
}

/// Рамка окна и выбранного чипа — своего поля в наборе нет.
pub const STRONG: u32 = 0xbfb4a3;

/// Рамка сфокусированного органа. Чернилами, а не цветом: окно тихое, и
/// синяя рамка набора в нём чужая.
pub const RING: u32 = 0x393530;

