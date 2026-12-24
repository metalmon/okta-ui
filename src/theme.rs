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
use gpui_component::{
    try_parse_background, try_parse_color, Theme, ThemeConfig, ThemeMode, ThemeRegistry, ThemeSet,
};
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
        const { std::cell::Cell::new(None) };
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
/// ([`LIGHT`]/[`DARK`]), а не по порядку.
///
/// **Молча не проглатывается ничего.** Отказом со словами возвращаются:
/// неизвестный ключ на любой глубине (`colours` рядом с `colors`,
/// `primery.background` внутри него, `theme` вместо `themes`), неизвестное имя
/// половины, явная пустота (`null`) на месте значения, негодное значение цвета
/// (`"FACC1F"` без решётки) и наложение, не назвавшее ни одной половины.
/// Каждый из этих случаев иначе доехал бы до окна тишиной и ящиковым — а то и
/// умолчальным для набора — видом, и причину после этого не узнать.
///
/// Отказ наложения палитру не отменяет: ящиковая ставится всё равно, и уже
/// поверх неё отказ уезжает словами — довод тот же, что у шрифтов в докстроке
/// [`install`], и порядок внутри тот же.
///
/// **Звать можно не один раз**: вид берётся из разобранной здесь палитры, а не
/// из склада тем, поэтому `install(cx)` на старте и `install_with(cx,
/// Some(…))` после чтения настроек — рабочая раскладка, и второй зов доезжает.
/// Сам склад (`ThemeRegistry`) при этом остаётся с той записью, что попала в
/// него первой: заменять записи набор не умеет
/// (`gpui-component-0.7.3/src/theme/registry.rs:154`). Живому виду это
/// безразлично, а вот список склада после второго зова покажет палитру первого
/// — если приложение этот список кому-то показывает, пусть знает.
pub fn install_with(cx: &mut App, overlay: Option<&str>) -> Result<(), String> {
    let shrifty = cx
        .text_system()
        .add_fonts(vec![Cow::Borrowed(GOLOS), Cow::Borrowed(JETBRAINS)])
        .map_err(|e| format!("шрифты не загружены, набор будет системным: {e}"));

    // Паника на разборе вшитого файла намеренна: он попадает в двоичный на
    // сборке, и целость обеих половин с обоими именами сторожат пробы
    // `tests/theme_file.rs` — сломаться разбор может только правкой самого
    // файла, и тогда лучше сразу и громко. Приём и довод те же, что в
    // `common/src/gui.rs` 1c-connect.
    let yashchikovaya =
        || serde_json::from_str::<ThemeSet>(THEME_JSON).expect("theme json: разбор вшитого файла");
    let (set, nalozheno): (ThemeSet, Result<(), String>) =
        match overlay.map(|extra| overlay_onto(THEME_JSON, extra)) {
            None => (yashchikovaya(), Ok(())),
            Some(Ok(set)) => (set, Ok(())),
            Some(Err(e)) => (yashchikovaya(), Err(e)),
        };

    // Половины берутся из разобранного набора, а НЕ из склада тем: склад
    // держит ту запись, что попала в него первой, и заменить её он не умеет
    // (`if !self.themes.contains_key(&theme.name)`,
    // `gpui-component-0.7.3/src/theme/registry.rs:154`). Читай мы половины
    // оттуда — второй зов `install_with` с наложением молча не доехал бы: вид
    // остался бы тем, что поставил первый зов.
    //
    // Здесь паника по той же причине, что выше: сериализуется уже разобранный
    // `ThemeSet`, и отказать `to_string` на нём нечем.
    let json = serde_json::to_string(&set).expect("theme json: сериализация разобранного набора");
    ThemeRegistry::global_mut(cx)
        .load_themes_from_str(&json)
        .expect("theme json: загрузка в склад тем");

    let polovina = |name: &str| {
        set.themes
            .iter()
            .find(|t| t.name.as_ref() == name)
            .cloned()
            .map(std::rc::Rc::new)
            .unwrap_or_else(|| panic!("половина {name:?} в палитре"))
    };
    let light = polovina(LIGHT);
    let dark = polovina(DARK);

    // Через `update`, а не `global_mut`: он же приводит в согласие смысловые
    // метки и основу набора (`sync_base`) и просит перерисовку. Мимо него
    // полосы прокрутки и текстовые виды остались бы на чужих умолчаниях, и
    // окно разошлось бы с чертежом молча.
    Theme::update(cx, |t| {
        // Обе половины регистрируются, и в работу берётся ТА, что выбрана
        // сейчас. Прежде здесь безусловно ставилась светлая — и повторный
        // зов (накладка палитры на живом окне) выбрасывал человека из
        // тёмной темы обратно в светлую, не спросив. Выбор половины — факт
        // человека, а не наш: ставим палитру, а не режим.
        t.light_theme = light.clone();
        t.dark_theme = dark.clone();
        if t.mode.is_dark() {
            t.apply_config(&dark);
        } else {
            t.apply_config(&light);
        }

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
/// Неизвестный ключ ловится не `deny_unknown_fields` (ни на `ThemeSet`, ни на
/// `ThemeConfig`, ни на `ThemeConfigColors` его нет, а снаружи он не
/// навешивается), а сверкой с образцом, который отдаёт сам набор: пустые
/// `ThemeSet`/`ThemeConfig`/`ThemeConfigColors` сериализуются КАЖДЫМ своим
/// именем — ни одно поле не помечено `skip_serializing_if`. Второй меры того
/// же перечня здесь нет, и сверяется ВСЯ глубина наложения, а не одни ключи
/// внутри `colors`: `{"theme":[…]}` и половина с ключом `colours` — такая же
/// немая опечатка, как `primery.background`, и отказ у них один.
///
/// Значения цветов сверяются `try_parse_color` — и только ею. Без этого
/// `"FACC1F"` без решётки доехало бы до
/// `try_parse_color(value).unwrap_or(default_theme.…)`
/// (`gpui-component-0.7.3/src/theme/schema.rs:693`) и окно получило бы
/// умолчание НАБОРА — даже не ящиковое значение.
///
/// **Переливы наложением не принимаются вовсе**, и это не недосмотр. Набор
/// разбирает свои поля НЕ одной дверью: `apply_color!` зовёт только
/// `try_parse_color` (перелива не примет), `apply_background_color!` —
/// `try_parse_theme_token` (примет), а `list_active`, `table_active` и
/// `selection` идут третьим путём, через `try_parse_background_clamped`
/// (`schema.rs:1026-1056`) — принимает он то же, что и второй, только гасит
/// прозрачность. Какое поле каким путём идёт, знает только сам набор, в своей
/// двухсотстрочной простыне вызовов; переписать это деление сюда значило бы
/// завести вторую меру того же — и она разошлась бы с первой на следующей же
/// версии набора. Поэтому сверка нарочно уже всех трёх дверей: домен приёма у
/// первой — подмножество остальных, значит прошедшее её разбирается ЛЮБОЙ, и
/// тихо осесть на умолчании набора не может ничто. Перелив же возвращается
/// отказом, который называет ключ — молчания и тут нет.
fn overlay_onto(base: &str, extra: &str) -> Result<ThemeSet, String> {
    let mut svod: Value =
        serde_json::from_str(base).map_err(|e| format!("палитра ящика не разобрана: {e}"))?;
    let extra: Value =
        serde_json::from_str(extra).map_err(|e| format!("наложение не разобрано: {e}"))?;

    let obrazets_nabora = serde_json::to_value(ThemeSet::default())
        .map_err(|e| format!("образец имён не получен у набора: {e}"))?;
    let obrazets_poloviny = serde_json::to_value(ThemeConfig::default())
        .map_err(|e| format!("образец имён не получен у набора: {e}"))?;
    sverit_imena(&extra, &obrazets_nabora, "")?;

    let halves = extra["themes"].as_array().map(Vec::as_slice).unwrap_or(&[]);
    if halves.is_empty() {
        // Наложение, не назвавшее ни одной половины, — это не «оставить как
        // есть», а не доехавшая настройка: вид будет ящиковым, и причину
        // приложению никто больше не скажет.
        return Err("наложение не называет ни одной половины".into());
    }

    for half in halves {
        sverit_imena(half, &obrazets_poloviny, "")?;

        let name = half["name"]
            .as_str()
            .ok_or_else(|| "у половины наложения нет имени".to_string())?
            .to_string();

        for (key, value) in half["colors"].as_object().into_iter().flatten() {
            let text = value
                .as_str()
                .ok_or_else(|| format!("цвет {key} назван не строкой: {value}"))?;
            if try_parse_color(text).is_err() {
                return Err(if try_parse_background(text).is_ok() {
                    format!("перелив наложением не принимается: {key} = {text:?}")
                } else {
                    format!("наложение называет негодный цвет: {key} = {text:?}")
                });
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

        // Сведённая половина разбирается здесь, а не только в хвосте: тут ещё
        // известно, какой ключ наложения её назвал, и отказ может назвать
        // путь. Нужно это там, где сверка имён бессильна по устройству:
        // образец `Option`-поля пустеет в `null`, и `"highlight": true` ничем
        // не отличим по образцу от законного `"font.size": 15` — тип поля
        // виден только разбору.
        let bazovaya = gnezdo.clone();
        slit(gnezdo, half);
        if serde_json::from_value::<ThemeConfig>(gnezdo.clone()).is_err() {
            return Err(vinovnyy_klyuch(&bazovaya, half));
        }
    }

    serde_json::from_value(svod).map_err(|e| format!("сведённая палитра не разобрана: {e}"))
}

/// Сверяет имена ключей `uzel` с именами `obrazets` — пустого экземпляра того
/// же типа, сериализованного набором, — и идёт вглубь, пока образец отвечает
/// картой.
///
/// Пустота (`null`) отказывается наравне с опечаткой: явный `null` в наложении
/// не «оставляет базовое», а затирает его в `None`, и набор подставляет на это
/// место своё умолчание — то есть тихо уводит вид дальше от ящикового, чем
/// любая опечатка.
///
/// Там, где карта есть у одной стороны и нет у другой, сверка отказывает, а не
/// пропускает, — и в обе стороны, они зеркальны:
///
/// - образец картой, наложение скаляром (`"colors": "oops"` — у
///   `ThemeConfigColors` `Option`-а нет, картой он отвечает всегда);
/// - наложение картой, образец скаляром или пустотой: поле
///   `ThemeConfig::highlight` — `Option<HighlightThemeStyle>`, и пустое оно
///   сериализуется в `null`, а не в карту имён, так что сверить `"systax"`
///   внутри `"highlight"` не с чем. Так же встретится и любое будущее поле
///   вида `Option<Struct>`.
///
/// В обоих случаях отказ называет путь и говорит словом, что стряслось. Разбор
/// сведённого тоже отбил бы иную из этих бед — но отказом общим, без пути: тот
/// же факт вторым носителем, и носители бы разошлись.
///
/// А вот пара «образец не карта, наложение не карта» пропускается, и иначе
/// нельзя: образец любого `Option`-поля пустеет в `null`, и законное
/// `"font.size": 15` или `"primary.background": "#FACC1F"` выглядит по
/// образцу ровно так же, как негодное `"highlight": true`. Тип поля сверке
/// имён не виден вовсе — он виден разбору, и там этот случай и ловится, с
/// путём: см. `vinovnyy_klyuch`.
fn sverit_imena(uzel: &Value, obrazets: &Value, put: &str) -> Result<(), String> {
    let Value::Object(nazvano) = uzel else {
        // Зеркало сторожа ниже: образец отвечает картой, а наложение на её
        // месте несёт скаляр. Отбить это успеет и `serde` на разборе
        // сведённого, но отказом общим — без пути и без слова «раздел», то
        // есть не тем, что обещано здесь. Один факт — один носитель, и
        // носитель этот тут.
        let gde = put.trim_end_matches('.');
        return match obrazets {
            Value::Object(_) if gde.is_empty() => Err(format!("наложение не карта вовсе: {uzel}")),
            Value::Object(_) => Err(format!("наложение называет раздел {gde} не картой: {uzel}")),
            _ => Ok(()),
        };
    };
    let Value::Object(izvestno) = obrazets else {
        return Err(format!(
            "наложение называет раздел {}, а имён внутри него набор не отдаёт — сверить нечем",
            put.trim_end_matches('.')
        ));
    };

    for (key, value) in nazvano {
        let Some(obrazets) = izvestno.get(key) else {
            return Err(format!("наложение называет неизвестный ключ: {put}{key}"));
        };
        if value.is_null() {
            return Err(format!(
                "наложение называет ключ {put}{key} пустотой — так базовое значение стирается в умолчание набора"
            ));
        }
        sverit_imena(value, obrazets, &format!("{put}{key}."))?;
    }

    Ok(())
}

/// Называет ключ наложения, на котором сведённая половина перестала
/// разбираться, — и чем он набору не угодил.
///
/// Зовётся только по факту неудачи: ключи перебираются по одному поверх
/// нетронутой базовой половины, и виноватым оказывается первый, с которым
/// разбор падает. Хватает одного верхнего уровня: ключи внутри `colors` сюда
/// не доходят — их имена сверены, а значения уже признаны цветами, и
/// `Option<SharedString>` примет любую строку.
///
/// Без этого отказ приходил бы с хвоста, от разбора всей палитры — общим, без
/// пути и без имени раздела.
fn vinovnyy_klyuch(baza: &Value, nalozhenie: &Value) -> String {
    for (key, value) in nalozhenie.as_object().into_iter().flatten() {
        let mut proba = baza.clone();
        let mut odin = serde_json::Map::new();
        odin.insert(key.clone(), value.clone());
        slit(&mut proba, &Value::Object(odin));

        if let Err(e) = serde_json::from_value::<ThemeConfig>(proba) {
            return format!(
                "наложение называет раздел {key} значением, которого набор на этом месте не принимает: {e}"
            );
        }
    }

    "сведённая половина набором не принята, а виноватый ключ не нашёлся".into()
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
    use gpui_component::ActiveTheme;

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

    /// Ящиковая палитра, разобранная отдельно от сведения.
    ///
    /// Сверять «неназванное осталось ящиковым» надо с НЕЙ, а не с числом,
    /// переписанным сюда из `theme/okta.json`: число совпало бы и с тем, что
    /// сведение вовсе ничего не взяло из базы, а подставило похожее. Проба
    /// обязана спрашивать, откуда значение, а не только какое оно.
    fn yashchikovaya() -> ThemeSet {
        serde_json::from_str(THEME_JSON).expect("ящиковая палитра разбирается")
    }

    #[test]
    fn an_overlay_changes_only_what_it_names() {
        let base = yashchikovaya();
        let set = overlay_onto(THEME_JSON, OVERLAY).unwrap();
        let light = half(&set, LIGHT);

        assert_eq!(
            light.colors.primary.as_deref(),
            Some("#FACC1F"),
            "названное берётся из наложения"
        );
        assert_eq!(
            light.colors.background,
            half(&base, LIGHT).colors.background,
            "неназванное остаётся ящиковым — тем самым значением, что в базе"
        );
    }

    #[test]
    fn an_overlay_of_one_half_leaves_the_other_whole() {
        let base = yashchikovaya();
        let set = overlay_onto(THEME_JSON, OVERLAY).unwrap();

        // Сперва — что наложение вообще легло. Без этого проба ниже прошла бы
        // и на сведении, которое возвращает базу нетронутой.
        assert_ne!(
            half(&set, LIGHT).colors.primary,
            half(&base, LIGHT).colors.primary,
            "названная половина обязана была смениться"
        );

        assert_eq!(
            serde_json::to_value(half(&set, DARK)).unwrap(),
            serde_json::to_value(half(&base, DARK)).unwrap(),
            "тёмную половину наложение не называло — она обязана совпасть с базой целиком"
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

    /// Опечатка МИМО `colors` немее всех: `ThemeSet` и `ThemeConfig` оба под
    /// `#[serde(default)]`, и `theme` вместо `themes` или `colours` вместо
    /// `colors` разобрались бы в пустое наложение — `Ok` и ящиковый вид без
    /// единого слова.
    #[test]
    fn a_key_misspelled_outside_colours_is_refused_too() {
        for (nalozhenie, slovo) in [
            (
                r##"{"theme":[{"name":"Okta Light","colors":{"primary.background":"#FACC1F"}}]}"##,
                "theme",
            ),
            (
                r##"{"themes":[{"name":"Okta Light","colours":{"primary.background":"#FACC1F"}}]}"##,
                "colours",
            ),
            (
                r##"{"themes":[{"name":"Okta Light","colors":{"primary.background":"#FACC1F"},"radius.large":8}]}"##,
                "radius.large",
            ),
        ] {
            let err = overlay_onto(THEME_JSON, nalozhenie).unwrap_err();
            assert!(err.contains(slovo), "отказ называет ключ {slovo}: {err}");
        }
    }

    /// Наложение, не назвавшее ни одной половины, — не «оставить как есть», а
    /// не доехавшая настройка.
    #[test]
    fn an_overlay_that_names_no_half_is_refused() {
        for nalozhenie in ["{}", r#"{"themes":[]}"#] {
            let err = overlay_onto(THEME_JSON, nalozhenie).unwrap_err();
            assert!(
                err.contains("половин"),
                "отказ говорит, чего не хватает: {err}"
            );
        }
    }

    /// Негодное ЗНАЧЕНИЕ немо иначе: имя верное, и набор, не разобрав его,
    /// подставит своё умолчание (`try_parse_color(value).unwrap_or(default_theme…)`,
    /// `schema.rs:693`) — вид уедет даже не к ящиковому, а к чужому.
    #[test]
    fn a_colour_that_does_not_parse_is_refused() {
        let err = overlay_onto(
            THEME_JSON,
            r##"{"themes":[{"name":"Okta Light","colors":{"primary.background":"FACC1F"}}]}"##,
        )
        .unwrap_err();

        assert!(
            err.contains("FACC1F"),
            "отказ называет негодное значение: {err}"
        );
    }

    /// Раздел, имён внутри которого набор не отдаёт, пропускать нельзя:
    /// `ThemeConfig::highlight` пустым сериализуется в `null`, а не в карту, и
    /// опечатку `systax` внутри него сверять не с чем — молча отбросил бы её
    /// `serde` на разборе сведённого. Так же встретится и любое будущее поле
    /// вида `Option<Struct>`.
    #[test]
    fn a_section_the_set_names_nothing_for_is_refused() {
        let err = overlay_onto(
            THEME_JSON,
            r##"{"themes":[{"name":"Okta Light","highlight":{"systax":{"color":"#FACC1F"}}}]}"##,
        )
        .unwrap_err();

        // Именно отказом «сверить нечем», а не «неизвестный ключ»: ключ-то
        // набору известен, неизвестны имена ВНУТРИ него.
        assert!(
            err.contains("highlight") && err.contains("раздел"),
            "отказ называет раздел и причину: {err}"
        );
    }

    /// Зеркало пробы выше: раздел назван скаляром там, где у набора карта.
    /// Отбить это успел бы и разбор сведённого — потому проба и спрашивает не
    /// про сам факт отказа, а про ПУТЬ и СЛОВО в нём: отказ обязан быть наш,
    /// со сверки, а не общий `serde`-овский с хвоста.
    #[test]
    fn a_section_named_by_a_scalar_is_refused_with_the_path() {
        let err = overlay_onto(
            THEME_JSON,
            r##"{"themes":[{"name":"Okta Light","colors":"oops"}]}"##,
        )
        .unwrap_err();

        assert!(
            err.contains("colors") && err.contains("раздел"),
            "отказ называет раздел и путь: {err}"
        );
        assert!(
            !err.contains("не разобрана"),
            "отказ обязан прийти со сверки, а не с разбора сведённого: {err}"
        );
    }

    /// Пара, которой сверка имён не берёт по устройству: образец пуст (`null`
    /// у любого `Option`-поля), наложение — не карта. Законное `"font.size":
    /// 15` и негодное `"highlight": true` отличает только тип поля, а его
    /// видит разбор, не образец. Отказ обязан прийти всё равно — и с путём.
    #[test]
    fn a_value_the_set_cannot_take_is_refused_with_the_path() {
        for nalozhenie in [
            r##"{"themes":[{"name":"Okta Light","highlight":true}]}"##,
            r##"{"themes":[{"name":"Okta Light","highlight":5}]}"##,
        ] {
            let err = overlay_onto(THEME_JSON, nalozhenie).unwrap_err();

            assert!(
                err.contains("highlight") && err.contains("раздел"),
                "отказ называет раздел и путь: {err}"
            );
            assert!(
                !err.contains("не разобрана"),
                "отказ обязан прийти со сведения половины, а не с разбора всей палитры: {err}"
            );
        }

        // И та же мера с другой стороны: законное поле с тем же устройством
        // образца обязано пройти, иначе отказ выше запретил бы наложению всё.
        let set = overlay_onto(
            THEME_JSON,
            r##"{"themes":[{"name":"Okta Light","font.size":15}]}"##,
        )
        .expect("законное поле половины наложением принимается");
        assert_eq!(
            half(&set, LIGHT).font_size,
            Some(15.),
            "названный кегль берётся из наложения"
        );
    }

    /// Перелив проходит `try_parse_background`, но половина полей набора идёт
    /// дверью `apply_color!`, которая его не примет и подставит своё
    /// умолчание. Какой ключ какой дверью — знает только набор, поэтому сверка
    /// нарочно уже обеих дверей, а перелив возвращается отказом по имени.
    #[test]
    fn a_gradient_is_refused_by_name() {
        let err = overlay_onto(
            THEME_JSON,
            r##"{"themes":[{"name":"Okta Light","colors":{"border":"linear-gradient(135deg, #4F46E5, #06B6D4)"}}]}"##,
        )
        .unwrap_err();

        assert!(
            err.contains("перелив") && err.contains("border"),
            "отказ называет и беду, и ключ: {err}"
        );
    }

    /// Явная пустота затирает базовое значение в `None`, а на `None` набор
    /// кладёт СВОЁ умолчание — это дальше от ящикового вида, чем любая
    /// опечатка, и уж точно не «оставить как было».
    #[test]
    fn an_explicit_emptiness_is_refused() {
        let err = overlay_onto(
            THEME_JSON,
            r##"{"themes":[{"name":"Okta Light","colors":{"primary.background":null}}]}"##,
        )
        .unwrap_err();

        assert!(
            err.contains("primary.background"),
            "отказ называет ключ, названный пустотой: {err}"
        );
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
                try_parse_color(
                    half(&yashchikovaya(), LIGHT)
                        .colors
                        .background
                        .as_deref()
                        .expect("ящиковая палитра называет фон")
                )
                .expect("ящиковый фон разбирается"),
                "неназванное наложением осталось тем самым значением, что в базе"
            );
        });
    }

    /// Второй зов обязан доехать. Склад тем держит запись, попавшую в него
    /// первой, и заменить её не умеет (`registry.rs:154`), поэтому вид берётся
    /// из разобранной палитры, а не из склада: иначе раскладка «`install` на
    /// старте, `install_with` после чтения настроек» молча оставила бы
    /// приложение с ящиковым видом.
    #[gpui::test]
    fn a_second_install_with_an_overlay_still_reaches_the_organs(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_component::init(cx);
            let _ = install(cx);

            let _ = install_with(cx, Some(OVERLAY));

            assert_eq!(
                cx.theme().primary,
                c(0xfacc1f),
                "наложение второго зова обязано доехать до органа"
            );

            // Та же мера с другой стороны, и она же — замер довода из
            // докстроки: склад после второго зова держит палитру ПЕРВОГО.
            // Читай `install_with` половины оттуда, как читал до этой правки,
            // проба выше была бы красной.
            assert_eq!(
                ThemeRegistry::global(cx).themes()[LIGHT].colors.primary,
                half(&yashchikovaya(), LIGHT).colors.primary,
                "склад заменять записи не умеет (registry.rs:154) — оттуда вид и не берётся"
            );
        });
    }
}

/// Второстепенный текст: подписи над полями, подстроки, пояснения.
///
/// **Это НЕ цвет подсказки в пустом поле.** Прежде оба брали из темы один
/// `muted.foreground`, и подсказка читалась набранным значением — владелец
/// увидел это на витрине 25.12.2026. Одна мера на два дела: подсказка
/// обязана быть светлее любого настоящего текста, а подпись — читаться.
///
/// Подсказку красит сам набор (`gpui_component` берёт `muted_foreground`
/// внутри поля, и перенаправить это нечем), поэтому `muted.foreground`
/// отдан ЕЙ и осветлён, а второстепенный текст ящика взял свою меру здесь.
pub fn caption(cx: &gpui::App) -> gpui::Hsla {
    use gpui_component::ActiveTheme;
    cx.theme().foreground.opacity(0.72)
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

    /// Ширина полоза переключателя на чипе.
    pub const SWITCH_W: Pixels = px(32.);
    /// Высота полоза. Правило: `SWITCH_THUMB + 2 * SWITCH_PAD == SWITCH_H`.
    pub const SWITCH_H: Pixels = px(18.);
    /// Кругляш внутри полоза.
    pub const SWITCH_THUMB: Pixels = px(14.);
    /// Поле между кругляшом и краем полоза.
    pub const SWITCH_PAD: Pixels = px(2.);
}
