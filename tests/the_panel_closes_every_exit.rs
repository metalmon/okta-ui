//! У панели три выхода — меню, крестик и возврат, — и во время правки имени
//! они сняты. Меру держит `Panel::shows_exits`, но мера бесполезна, если
//! отрисовка её не читает: дверь, прорисованная безусловно, уводит с панели
//! и теряет набранное молча. Проба в модуле читает саму меру, этот сторож —
//! что все три двери на неё опираются, а действие в подвале не опирается.

fn render() -> String {
    let src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/panel.rs"),
    )
    .unwrap();
    src.split("fn render(")
        .nth(1)
        .expect("у Panel есть render")
        .to_string()
}

#[test]
fn every_exit_is_drawn_through_the_measure() {
    let render = render();
    for (ungated, door) in [
        ("when_some(self.menu, ", "меню"),
        ("when_some(self.on_back, ", "возврат"),
    ] {
        assert!(
            !render.contains(ungated),
            "{door} прорисован безусловно: уйти с панели во время правки имени и потерять набранное можно именно здесь"
        );
    }
    assert!(
        render.contains(".when(shows_exits,"),
        "крестик прорисован без меры выходов — закрыть панель во время правки значит потерять правку молча"
    );
}

#[test]
fn the_footer_action_is_not_an_exit() {
    assert!(
        !render().contains("self.action.filter"),
        "действие в подвале относится к содержимому, а не к имени: правка его не гасит"
    );
}
