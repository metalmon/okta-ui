//! Вид: палитра, кегли, отступы.
//!
//! Палитра живёт в `theme/okta.json`, власть по облику — в `DESIGN.md`. Здесь
//! остались только кегли, веса, поля и роста: числа, которых файл темы не
//! несёт. Цветовых констант в этом файле нет ни одной.
//!
//! Ставится поверх темы gpui-component, после его `init`.
//!
//! **Умолчаний набора после этого не остаётся ни одного.** Соблазнительно
//! думать, что файл темы задаёт часть полей, а прочее достаётся набору — это
//! неправда. `ThemeColor::apply_config`
//! (`gpui-component-0.7.3/src/theme/schema.rs:695-710`) пишет КАЖДОЕ поле, и
//! в обеих ветках: есть значение в файле — разобранное из файла, нет — либо
//! умолчание набора, либо запасное, посчитанное тут же от наших же,
//! только что положенных полей (`fallback = self.border`,
//! `self.background.blend(self.primary…)` и так далее). Отсюда и проба
//! `every_named_role_is_set_in_both_halves`: непоставленная роль не всплывёт
//! вопросом, она молча поедет на чужом или выведенном значении.

use gpui::{px, App};
use gpui_component::{Theme, ThemeConfigColors, ThemeMode, ThemeRegistry, ThemeSet};
use serde_json::Value;
use std::borrow::Cow;

// Палитра обеих половин живёт одним носителем — `theme/okta.json`
// (`DESIGN.md`, разделы «Colors») — а не здесь вторым числом. Цветовых
// констант в этом файле больше нет ни одной (ревью задачи 4, находка 3):
// даже бегунок полосы прокрутки, у которого своей геометрии файл темы не
// несёт, берёт цвет у `cx.theme()` в `apply_scrollbar`, а не у числа.

pub const SANS: &str = "Golos Text";
pub const MONO: &str = "JetBrains Mono";

/// Имена половин в `theme/okta.json`.
pub const LIGHT: &str = "Okta Light";
pub const DARK: &str = "Okta Dark";

/// Вид: обе половины вшиты в двоичный на сборке, а не читаются с диска —
/// окно уезжает одним файлом, и рядом с ним нет каталога тем.
///
/// Роль под карточку: в наборе `card` нет вовсе (решение задачи 2). Ключ
/// файла — `group_box.background`, не `table.background`: своего `Table` у
/// нас нет (дерево, список, поток, панель поиска и код — свои), а
/// `group_box` уже несёт ровно этот тон по умолчанию набора и по смыслу
/// читается вернее — рамка-контейнер, а не таблица. `secondary` для этого не
/// годится — она занята приглушённым фоном, слить роли значит сдвинуть вид.
const THEME_JSON: &str = include_str!("../theme/okta.json");

// Последняя ширина бегунка, положенная `apply_scrollbar` — только для
// пробы `switching_the_half_keeps_its_scrollbar_geometry`. Довод — в
// докстроке `apply_scrollbar`.
#[cfg(test)]
thread_local! {
    static LAST_SCROLLBAR_THUMB_WIDTH: std::cell::Cell<Option<gpui::Pixels>> =
        std::cell::Cell::new(None);
}

/// Шрифты везём с собой: на машине заказчика и на Астре их нет, а окно уезжает
/// программой. Оба переменные (`[wght]`), обе лицензии OFL 1.1 лежат рядом.
const GOLOS: &[u8] = include_bytes!("../fonts/GolosText.ttf");
const JETBRAINS: &[u8] = include_bytes!("../fonts/JetBrainsMono.ttf");

/// Кладёт вид на тему набора. Звать после `gpui_component::init`.
///
/// Отказ возвращается, а не печатается: у оконной программы на Windows консоли
/// нет, и `eprintln!` ушёл бы в никуда. Сказать человеку — дело вызывающего.
///
/// **Порядок внутри функции — часть договора, а не вкус.** Палитра ставится
/// ДО возврата отказа шрифтов: на машине без Golos (Астра, машина заказчика)
/// `add_fonts` отказывает, и если бы отказ уходил раньше палитры, окно
/// получило бы вместе с системным шрифтом ещё и чужую, умолчальную палитру
/// набора — вместо своей, тёплой, с системным шрифтом поверх. Пробы на этот
/// случай нет и быть не может: заставить `add_fonts` отказать в пробе нечем.
pub fn install(cx: &mut App) -> Result<(), String> {
    install_with(cx, None)
}

/// То же, что [`install`], плюс наложение: строка JSON той же формы, что
/// `theme/okta.json`, в которой приложение называет ТОЛЬКО свои отличия.
///
/// Неназванное остаётся ящиковым — наложение не обязано везти шестьдесят
/// цветов, чтобы сдвинуть один. Названная половина ищется по имени
/// ([`LIGHT`]/[`DARK`]), а не по порядку; неизвестное имя половины и
/// неизвестный ключ цвета возвращаются отказом со словами, а не глотаются
/// молча: опечатка в ключе иначе доехала бы до окна тишиной.
///
/// Отказ наложения палитру не отменяет: ящиковая ставится всё равно, и уже
/// поверх неё отказ уезжает словами — довод тот же, что у шрифтов в докстроке
/// [`install`], и порядок внутри тот же.
pub fn install_with(cx: &mut App, overlay: Option<&str>) -> Result<(), String> {
    let shrifty = cx
        .text_system()
        .add_fonts(vec![Cow::Borrowed(GOLOS), Cow::Borrowed(JETBRAINS)])
        .map_err(|e| format!("шрифты не загружены, набор будет системным: {e}"));

    let (json, nalozheno): (Cow<str>, Result<(), String>) =
        match overlay.map(|extra| overlay_onto(THEME_JSON, extra)) {
            None => (Cow::Borrowed(THEME_JSON), Ok(())),
            // Обратно в строку, а не в обход склада тем: половины обязаны
            // попасть в `ThemeRegistry` под своими именами одинаково — и со
            // наложением, и без него.
            Some(Ok(set)) => (
                Cow::Owned(serde_json::to_string(&set).expect("theme json")),
                Ok(()),
            ),
            Some(Err(e)) => (Cow::Borrowed(THEME_JSON), Err(e)),
        };

    // Паника здесь намеренна: файл вшит в двоичный на сборке, и целость обеих
    // половин с обоими именами сторожат пробы `tests/theme_file.rs` —
    // сломаться разбор может только правкой самого файла, и тогда лучше
    // сразу и громко. Приём и довод те же, что в `common/src/gui.rs`
    // 1c-connect.
    let reg = ThemeRegistry::global_mut(cx);
    reg.load_themes_from_str(&json).expect("theme json");
    let light = reg.themes()[LIGHT].clone();
    let dark = reg.themes()[DARK].clone();

    // Через `update`, а не `global_mut`: он же приводит в согласие смысловые
    // метки и основу набора (`sync_base`) и просит перерисовку. Мимо него
    // полосы прокрутки и текстовые виды остались бы на чужих умолчаниях, и
    // окно разошлось бы с чертежом молча.
    Theme::update(cx, |t| {
        // Тёмную половину только регистрируем: в работу её берёт `mode()`,
        // когда кто-то переключит режим. `apply_config` ниже ставит текущей
        // именно светлую — ровно тот вид, что раньше тыкался полем за полем.
        t.dark_theme = dark;
        t.apply_config(&light);

        // Фокус у нас говорит рамкой, а не свечением. У набора на это есть
        // свой выключатель: с `focus_ring = false` он не рисует нимб вокруг
        // органа, а подкрашивает его собственную рамку тем же `ring`.
        // Своего поля в `ThemeConfig` у этого выключателя нет вовсе — он
        // живёт только на самой `Theme`, и файл темы его не несёт, сколько
        // ни переноси остальное. Строкой кода он остаётся не по недосмотру.
        t.focus_ring = false;
    });

    apply_scrollbar(cx);

    nalozheno.and(shrifty)
}

/// Сводит наложение `extra` с палитрой `base`: названное наложением берётся
/// из него, неназванное остаётся базовым.
///
/// Сведение идёт над разобранным JSON, а не полем за полем. Так оно и
/// задумано набором: `ThemeColor::apply_config`
/// (`gpui-component-0.7.3/src/theme/schema.rs:682`) кладёт только те ключи,
/// что в `ThemeConfigColors` оказались `Some`, а на месте `None` берёт
/// значение основы — то есть наложение достаточно свести ДО разбора в
/// `ThemeSet`, и второго механизма заводить не надо. Полем за полем вышло бы
/// две с лишним сотни строк — список имён, который уже есть у набора.
///
/// Неизвестный ключ цвета ловится не `deny_unknown_fields` (его на
/// `ThemeConfigColors` нет, и снаружи он не навешивается), а сверкой с
/// перечнем, который отдаёт сам набор: пустые `ThemeConfigColors`
/// сериализуются КАЖДЫМ своим именем — ни одно поле не помечено
/// `skip_serializing_if`. Второй меры того же перечня здесь нет.
fn overlay_onto(base: &str, extra: &str) -> Result<ThemeSet, String> {
    let mut svod: Value =
        serde_json::from_str(base).map_err(|e| format!("палитра ящика не разобрана: {e}"))?;
    let extra: Value =
        serde_json::from_str(extra).map_err(|e| format!("наложение не разобрано: {e}"))?;

    let izvestnye = match serde_json::to_value(ThemeConfigColors::default()) {
        Ok(Value::Object(m)) => m,
        _ => return Err("перечень ключей цвета не получен у набора".into()),
    };

    for half in extra["themes"].as_array().map(Vec::as_slice).unwrap_or(&[]) {
        let name = half["name"]
            .as_str()
            .ok_or_else(|| "у половины наложения нет имени".to_string())?
            .to_string();

        for key in half["colors"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(k, _)| k)
        {
            if !izvestnye.contains_key(key) {
                return Err(format!("наложение называет неизвестный ключ цвета: {key}"));
            }
        }

        let gnezdo = svod["themes"]
            .as_array_mut()
            .and_then(|halves| {
                halves
                    .iter_mut()
                    .find(|t| t["name"].as_str() == Some(&name))
            })
            .ok_or_else(|| format!("наложение называет неизвестную половину: {name}"))?;

        slit(gnezdo, half);
    }

    serde_json::from_value(svod).map_err(|e| format!("сведённая палитра не разобрана: {e}"))
}

/// Кладёт `from` поверх `into`: карты сводятся ключ за ключом вглубь, всё
/// прочее заменяется целиком.
fn slit(into: &mut Value, from: &Value) {
    match (into, from) {
        (Value::Object(a), Value::Object(b)) => {
            for (k, v) in b {
                slit(a.entry(k.clone()).or_insert(Value::Null), v);
            }
        }
        (a, b) => *a = b.clone(),
    }
}

/// Вид полосы прокрутки: тонкая, в поле, цвет берёт `cx.theme()` (находка 3
/// ревью задачи 4), а геометрию — свою, её файл темы не несёт.
///
/// Звать и из `install`, и из `mode` — оба раза, одной дверью. Зовётся не
/// только из `install`: `Theme::update`/`Theme::change` безусловно зовут
/// `sync_base` (`gpui-component-0.7.3/src/theme/mod.rs:332`), а тот
/// пересобирает `gpui_base::Theme` заново через `base_theme()` — своим
/// бегунком без ширины (там есть только цвет, см. `mod.rs:411-444`), затирая
/// прямую правку. Не звать это здесь повторно после каждой смены половины —
/// и бегунок после первого же `mode()` садится на умолчание набора (6px),
/// хотя цвет (он идёт из той же темы) остаётся на вид правильным — находка 2
/// ревью задачи 4.
fn apply_scrollbar(cx: &mut App) {
    let thumb = Theme::global(cx).scrollbar_thumb;
    let thumb_hover = Theme::global(cx).scrollbar_thumb_hover;
    let thumb_width = px(3.);

    // Видно только пробе `switching_the_half_keeps_its_scrollbar_geometry`:
    // `gpui_base::ScrollbarStyles`/`ScrollbarThumbStyle` — билдер только на
    // запись, ни одно поле не читается назад снаружи крейта (приватны поля,
    // приватен и резолвер `style_for_normal`, проверено по исходникам
    // `gpui-base-0.7.3/src/scrollbar.rs`). Другого способа поймать «mode()
    // забыл положить бегунок заново» снаружи нет.
    #[cfg(test)]
    LAST_SCROLLBAR_THUMB_WIDTH.with(|w| w.set(Some(thumb_width)));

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
                .thumb(|s| s.bg(thumb).width(thumb_width).inset(px(6.)).radius(px(2.)))
                .thumb_hover(|s| s.bg(thumb_hover).width(px(5.)).inset(px(5.)).radius(px(2.)))
                .thumb_active(|s| s.bg(thumb_hover).width(px(5.)).inset(px(5.)).radius(px(2.))),
        );
    cx.set_global(gpui_base::Theme { scrollbar, ..base });
}

/// Меняет половину вида — одной дверью, поверх [`Theme::change`].
///
/// `install` уже положил обе половины (`light_theme`/`dark_theme`) своими,
/// из `theme/okta.json`; `Theme::change` их не трогает — он лишь просит
/// набор перечитать ту из двух, что уже числится текущей или сменной, и
/// прогоняет её через [`Theme::apply_config`], откуда и доезжает до
/// органов: они читают цвет у `cx.theme()`, а не у себя (задача 2), и смена
/// доходит до каждого при первой же перерисовке.
///
/// `apply_scrollbar` зовётся и здесь: `Theme::change` сам зовёт `sync_base`
/// безусловно, и тот стирает прямую правку `gpui_base::Theme`, которую
/// положил `install` — находка 2 ревью задачи 4.
pub fn mode(choice: ThemeMode, cx: &mut App) {
    Theme::change(choice, None, cx);
    apply_scrollbar(cx);
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{rgb, Hsla, Rgba, TestAppContext};
    use gpui_component::{ActiveTheme, ThemeConfig};

    /// Только для проб: производство цвет у чисел больше не берёт (находка 3
    /// ревью задачи 4) — числа здесь нужны лишь затем, чтобы сверить
    /// ожидаемый результат с тем, что фактически положил `install`/`mode`.
    fn c(hex: u32) -> Hsla {
        let rgba: Rgba = rgb(hex);
        rgba.into()
    }

    /// Половина меняется на лету: органы берут цвет у темы (задача 2), и
    /// смена обязана доезжать до них, а не только до подложки окна (на что
    /// смотреть ревьюеру, 4).
    #[gpui::test]
    fn switching_the_half_changes_what_the_organs_read(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_component::init(cx);
            // Отказ шрифтов тут не считается: вид ставится раньше него
            // (довод — в докстроке `install`), а шрифт для этой пробы не важен.
            let _ = install(cx);

            assert_eq!(cx.theme().background, c(0xf5f2ee), "начало — светлая половина");

            mode(ThemeMode::Dark, cx);

            assert_eq!(
                cx.theme().background,
                c(0x1c1a17),
                "орган обязан увидеть тёмную подложку, а не только окно"
            );
        });
    }

    /// `Theme::change` зовёт `sync_base` безусловно (находка 2 ревью задачи
    /// 4) и тот пересобирает `gpui_base::Theme` заново чужим бегунком без
    /// ширины — прямая правка `install` пропадает, если `mode` не кладёт её
    /// заново. Снаружи `gpui_base::ScrollbarStyles` не читается ни одним
    /// полем (см. докстроку `apply_scrollbar`), поэтому сверяем через
    /// `LAST_SCROLLBAR_THUMB_WIDTH`, которую сама же `apply_scrollbar`
    /// пишет при каждом вызове — она же докажет и факт вызова, и ширину.
    #[gpui::test]
    fn switching_the_half_keeps_its_scrollbar_geometry(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_component::init(cx);
            let _ = install(cx);

            // Только после смены половины: `install` тоже зовёт
            // `apply_scrollbar`, и сброс не даёт её вызову замаскировать
            // пропущенный вызов внутри `mode`.
            LAST_SCROLLBAR_THUMB_WIDTH.with(|w| w.set(None));

            mode(ThemeMode::Dark, cx);

            assert_eq!(
                LAST_SCROLLBAR_THUMB_WIDTH.with(|w| w.get()),
                Some(px(3.)),
                "mode() обязан заново положить наш бегунок после sync_base"
            );
        });
    }

    /// Половина берётся по имени, а не по порядку: тот же довод, что у
    /// `both_halves_are_found_by_the_names_install_asks_for` в
    /// `tests/theme_file.rs` — `ThemeSet::themes` это список, и порядок в
    /// файле никто не обещал.
    fn half<'a>(set: &'a ThemeSet, name: &str) -> &'a ThemeConfig {
        set.themes
            .iter()
            .find(|t| t.name.as_ref() == name)
            .unwrap_or_else(|| panic!("половина {name:?} в сведённой палитре"))
    }

    /// Наложение, каким его шлёт приложение: одно отличие, а не шестьдесят
    /// цветов. Ключ `primary.background` ложится в поле `colors.primary` —
    /// имя поля у набора короче ключа файла (`gpui-component-0.7.3`,
    /// `src/theme/schema.rs`).
    const OVERLAY: &str = r##"{"themes":[{"name":"Okta Light","mode":"light","colors":{"primary.background":"#FACC1F"}}]}"##;

    #[test]
    fn an_overlay_changes_only_what_it_names() {
        let set = overlay_onto(THEME_JSON, OVERLAY).unwrap();
        let light = half(&set, LIGHT);

        assert_eq!(
            light.colors.primary.as_deref(),
            Some("#FACC1F"),
            "названное берётся из наложения"
        );
        assert_eq!(
            light.colors.background.as_deref(),
            Some("#F5F2EE"),
            "неназванное остаётся ящиковым"
        );
    }

    #[test]
    fn an_overlay_of_one_half_leaves_the_other_whole() {
        let set = overlay_onto(THEME_JSON, OVERLAY).unwrap();

        assert_eq!(
            half(&set, DARK).colors.background.as_deref(),
            Some("#1C1A17"),
            "тёмную половину наложение не называло"
        );
    }

    #[test]
    fn an_unknown_key_is_refused_with_words() {
        let err = overlay_onto(
            THEME_JSON,
            r##"{"themes":[{"name":"Okta Light","mode":"light","colors":{"primery.background":"#FACC1F"}}]}"##,
        )
        .unwrap_err();

        assert!(
            err.contains("primery.background"),
            "отказ называет ключ: {err}"
        );
    }

    /// Опечатка в имени половины — такая же немая беда, как опечатка в ключе:
    /// молча добавленная третья половина никуда не доедет, и приложение
    /// увидит ящиковый вид вместо своего.
    #[test]
    fn an_unknown_half_is_refused_with_words() {
        let err = overlay_onto(
            THEME_JSON,
            r##"{"themes":[{"name":"Okta Lite","mode":"light","colors":{"primary.background":"#FACC1F"}}]}"##,
        )
        .unwrap_err();

        assert!(err.contains("Okta Lite"), "отказ называет половину: {err}");
    }

    /// Сведённая палитра обязана доехать до органов, а не остаться в
    /// `ThemeSet`: по пути она ещё раз сериализуется в строку для склада тем
    /// (`ThemeRegistry`), и сверка формы этого круга не видит — вид видит
    /// только то, что читает `cx.theme()`.
    #[gpui::test]
    fn an_overlay_reaches_what_the_organs_read(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_component::init(cx);
            let _ = install_with(cx, Some(OVERLAY));

            assert_eq!(
                cx.theme().primary,
                c(0xfacc1f),
                "орган обязан увидеть цвет наложения"
            );
            assert_eq!(
                cx.theme().background,
                c(0xf5f2ee),
                "неназванное наложением осталось ящиковым"
            );
        });
    }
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
