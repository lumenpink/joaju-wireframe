use joaju_wireframe::{render_wireframe_svg, render_wireframe_typst};

#[test]
fn test_render_wireframe_simple_form() {
    let source = r#"
    Login:    | "usuaria@exemplo.com"
    Senha:    | "*******"
    [Entrar]  | [Cancelar]
    "#;

    let typst =
        render_wireframe_typst(source).expect("Wireframe should parse and render successfully");

    assert!(typst.contains("#grid"), "Output must contain Typst grid");
    assert!(
        typst.contains("usuaria@exemplo.com"),
        "Output must contain input value"
    );
    assert!(typst.contains("Entrar"), "Output must contain button label");
    assert!(
        typst.contains("Cancelar"),
        "Output must contain button label"
    );
}

#[test]
fn test_render_wireframe_salt_window_with_controls() {
    let source = r#"{+
      "Janela de Configuração"
      --
      [X] Notificações ativas | [ ] Modo escuro
      (X) Servidor Primário   | ( ) Servidor Secundário
      ^Selecionar Região^     | <Tag: Produção>
      (O) Auto-backup         | [========.. 80%]
    }"#;

    let typst =
        render_wireframe_typst(source).expect("Salt window syntax should parse successfully");

    assert!(typst.contains("#grid") || typst.contains("#rect"));
    assert!(typst.contains("Janela de Configuração"));
    assert!(typst.contains("Notificações ativas"));
    assert!(typst.contains("Servidor Primário"));
    assert!(typst.contains("Produção"));
}

#[test]
fn test_render_wireframe_tabs() {
    let source = r#"
    {/ Geral | Segurança | Notificações }
    Conteúdo da aba ativa
    "#;

    let typst = render_wireframe_typst(source).expect("Tabs should render successfully");
    assert!(typst.contains("Geral"));
    assert!(typst.contains("Segurança"));
    assert!(typst.contains("Notificações"));
}

#[test]
fn test_render_wireframe_svg() {
    let source = r#"{+
      [OK]
    }"#;

    let svg = render_wireframe_svg(source).expect("SVG should render");
    assert!(svg.starts_with("<svg"), "Must start with <svg");
}
