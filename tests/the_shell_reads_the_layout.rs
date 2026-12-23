#[test]
fn the_shell_does_not_recompute_what_the_layout_already_gave() {
    let src = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/shell.rs"),
    ).unwrap();
    let render = src.split("fn render(").nth(1).expect("у Shell есть render");
    for forbidden in ["viewport - rail_w", "viewport - r.rail", "- r.reserve"] {
        assert!(!render.contains(forbidden),
            "середину считает раскладка, а не отрисовка: в render нашлось «{forbidden}»");
    }
}
