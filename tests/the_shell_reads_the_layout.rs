//! `Shell::render` не должен пересчитывать то, что уже дала раскладка
//! (`layout`/`layout_with` в `src/shell.rs`) — середина, запас под панель и
//! прочее приходят готовыми полями `Layout`, а не повторным `viewport -
//! rail_w` на месте отрисовки. Этот сторож читает тело самого `render` и
//! ищет там запрещённые формулы по исходнику.

/// Снимает `//` и `/* */` комментарии — тем же приёмом, что
/// `tests/the_dialog_closes_through_one_handler.rs`. Без этого честный
/// комментарий в `render`, назвавший снятую формулу по имени (например,
/// объясняющий, почему `viewport - rail_w` больше не считается на месте),
/// читался бы сторожем как сама формула — и падал бы на чужом, законном
/// упоминании.
fn strip_comments(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let mut rest = src;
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

/// Тело `Shell::render`, без комментариев и без всего, что лежит СНАРУЖИ
/// самой функции. Срез закрывается на парной `}` тела — считаем скобки от
/// открывающей и идём, пока глубина не вернётся к нулю, — а не до конца
/// файла и не до следующей метки по тексту.
///
/// Так надёжнее, чем резать «от `fn render(` до EOF»: в `shell.rs`
/// `#[cfg(test)] mod tests` сейчас стоит ВЫШЕ `render`, и потому в старом
/// срезе не попадал случайно — по раскладке файла, не по замыслу. Перенеси
/// кто-нибудь модуль проб вниз по обычаю Rust, он вошёл бы в срез целиком —
/// а в нём законно живёт, например, `- r.reserve` (`layout_keeps_work_floor`
/// и соседи). Брать ровно тело функции, какой бы она глубины скобок ни
/// была и что бы ни стояло до или после неё в файле, этого не допускает.
///
/// **Предел счёта, названный прямо, а не найденный позже всех.** Скобки
/// считаются по символам ПОСЛЕ снятия комментариев — не по синтаксису. Счёт
/// не знает, что такое строковый или символьный литерал и что такое
/// макрос: `{`/`}` ВНУТРИ строки (скажем, `"{"`) для него ничем не
/// отличается от настоящей скобки кода и собьёт глубину так же, как и
/// снаружи — тело `render` тогда закроется не на своей парной `}`, а
/// раньше или позже настоящей границы, и опасность ровно та же, от какой
/// этот сторож чинили: случайно захваченный (или, наоборот, упущенный)
/// кусок файла. Сегодня в теле `render` такого литерала нет, и предел не
/// срабатывает — это измерено подменой (временная `"{"` внутри `render` в
/// `src/shell.rs`, прогон `cargo test -j 2 --test
/// the_shell_reads_the_layout`), а не принято на слово. В историю коммитов
/// этот замер не уехал — подмены делались и отменялись самим прогоном,
/// а не коммитом. Появись такой литерал — читай снова отсюда, а не считай
/// совпадение счётчика с границей функции гарантией само по себе.
fn render_body() -> String {
    let src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/shell.rs"),
    )
    .unwrap();
    let src = strip_comments(&src);
    let after_sig = src
        .split("fn render(")
        .nth(1)
        .expect("у Shell есть render");
    let brace_start = after_sig.find('{').expect("у render есть тело");
    let body_and_rest = &after_sig[brace_start + 1..];

    let mut depth: i32 = 1;
    let mut end = body_and_rest.len();
    for (i, ch) in body_and_rest.char_indices() {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    end = i;
                    break;
                }
            }
            _ => {}
        }
    }
    assert_eq!(
        depth, 0,
        "парная закрывающая скобка тела render не нашлась — счёт дошёл до конца файла молча, и срез стал \
         хвостом файла до EOF, а не телом функции: сторож ослеп ровно тем способом, от \
         которого его чинили"
    );
    body_and_rest[..end].to_string()
}

#[test]
fn the_shell_does_not_recompute_what_the_layout_already_gave() {
    let render = render_body();
    for forbidden in ["viewport - rail_w", "viewport - r.rail", "- r.reserve"] {
        assert!(
            !render.contains(forbidden),
            "середину считает раскладка, а не отрисовка: в render нашлось «{forbidden}»"
        );
    }
}
