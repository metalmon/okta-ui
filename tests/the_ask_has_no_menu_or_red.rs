//! «Важный вопрос» держит два запрета закона экрана (`interface-blocks.md`,
//! «Экран запроса разрешения»): меню прочих действий нет — здесь только
//! развилка да/нет; красной кнопки нет — отказ не беда. Первый запрет
//! `Button` и так не нарушить: у кнопки ящика есть только `Plain` и
//! `Primary`, `Danger` в наборе нет вовсе. Второй дыру оставляет — красный
//! можно получить и без кнопки, прямым цветом `cx.theme().danger` на любом
//! другом элементе, а пробе в модуле (`#[cfg(test)] mod tests`) отрисовка
//! не видна («органы не отрисовывают в пробах»). Этот сторож читает исходник
//! `src/ask.rs`, как `the_panel_closes_every_exit.rs` читает `Panel`.
//!
//! **Путь к красному в обход слова `danger` — `Chip` с `Mark::Bad`**
//! (красит `t.danger`, `src/chip.rs:44`): если `ask.rs` когда-нибудь
//! поставит такой чип, слова `danger` в его собственном тексте не
//! появится, а красный — появится. Запрет на `Mark::Bad` эту щель
//! закрывает. **Перечень косвенных путей к красному неполон по устройству**
//! — как и перечень невидимых знаков в `is_line_device` (`src/ask.rs`):
//! это не обход всех органов ящика, которые где-либо красят `t.danger`, а
//! названный один. Полнота тут не гарантия, а порог, который снижается при
//! следующей находке.

/// Код самого органа, без проб и без комментариев.
///
/// Срез — всё до первого `#[cfg(test)]`, а не тело одного `render`: красный
/// можно внести и в помощника, которого `render` зовёт (`column`,
/// `arrow_icon`), а он выше `render` по файлу. Резать от `fn render(`, как
/// `the_shell_reads_the_layout.rs`, оставило бы такой помощник вне обхода.
/// Резать по счёту скобок — хрупко к любой вложенной `{}` внутри. Отрезка
/// по `#[cfg(test)]` не хрупкая к месту, где лежит код: ловит ВЕСЬ орган,
/// где бы его часть ни стояла, и не читает `mod tests` — там пробы вправе
/// называть запретные слова по имени, не оставаясь заложниками сторожа.
///
/// Комментарии снимаются отдельным проходом: честное объяснение правила в
/// комментарии («красного нет — отказ не беда») не обязано ронять пробу,
/// обязана ронять её только сама подмена в коде.
fn code_without_comments() -> String {
    let src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/ask.rs"),
    )
    .unwrap();
    assert!(
        src.contains("#[cfg(test)]"),
        "охват тоже проба: в файле нет метки `#[cfg(test)]` — отрезка зерна не даст, обойдёт весь файл молча"
    );
    let production = src.split("#[cfg(test)]").next().unwrap();

    let mut out = String::with_capacity(production.len());
    let mut rest = production;
    while !rest.is_empty() {
        if rest.starts_with("//") {
            match rest.find('\n') {
                Some(nl) => rest = &rest[nl..],
                None => rest = "",
            }
        } else if rest.starts_with("/*") {
            match rest.find("*/") {
                Some(end) => rest = &rest[end + 2..],
                None => rest = "",
            }
        } else {
            let ch = rest.chars().next().unwrap();
            out.push(ch);
            rest = &rest[ch.len_utf8()..];
        }
    }
    out
}

#[test]
fn the_screen_draws_no_menu() {
    assert!(
        !code_without_comments().contains("Menu"),
        "меню прочих действий запрещено законом экрана: здесь только развилка да/нет"
    );
}

#[test]
fn the_screen_paints_nothing_with_danger() {
    let code = code_without_comments();
    assert!(
        !code.contains("danger"),
        "красной кнопки/цвета нет: отказ — не беда, а не ошибка"
    );
    assert!(
        !code.contains("Mark::Bad"),
        "Chip с Mark::Bad красит t.danger (chip.rs:44) — тот же красный в обход слова danger"
    );
}
