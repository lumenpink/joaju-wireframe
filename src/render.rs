use crate::parser::{parse_wireframe, Widget, WireframeDiagram, WireframeRow};
use std::fmt::Write;

pub fn escape_typst_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            _ => out.push(c),
        }
    }
    out
}

pub fn render_widget_typst(widget: &Widget) -> String {
    match widget {
        Widget::Text(text) => {
            format!(
                "[#align(left + horizon)[#text(size: 9.5pt, \"{}\")]]",
                escape_typst_string(text)
            )
        }
        Widget::Button(label) => {
            format!(
                "[#box(radius: 3pt, fill: luma(238), stroke: 0.75pt + luma(140), inset: (x: 8pt, y: 5pt))[#align(center + horizon)[#text(weight: \"bold\", size: 9pt, \"{}\")]]]",
                escape_typst_string(label)
            )
        }
        Widget::TextInput(val) => {
            let content = if val.is_empty() {
                "#text(fill: luma(160), style: \"italic\", size: 9pt, \"...\")".to_string()
            } else {
                format!(
                    "#text(fill: luma(40), size: 9pt, \"{}\")",
                    escape_typst_string(val)
                )
            };
            format!(
                "[#box(radius: 3pt, fill: luma(253), stroke: 0.75pt + luma(175), inset: (x: 7pt, y: 5pt), width: 100%)[#align(left + horizon)[{}]]]",
                content
            )
        }
        Widget::Checkbox { label, checked } => {
            let box_glyph = if *checked {
                "[#box(radius: 2pt, fill: luma(70), stroke: 0.75pt + luma(50), width: 10pt, height: 10pt)[#align(center + horizon)[#text(fill: white, size: 7.5pt, weight: \"bold\", \"✓\")]]]"
            } else {
                "[#box(radius: 2pt, fill: luma(250), stroke: 0.75pt + luma(140), width: 10pt, height: 10pt)[]]"
            };
            format!(
                "[#box[#grid(columns: (auto, auto), gutter: 5pt, align: horizon, {}, [#text(size: 9pt, \"{}\")])]]",
                box_glyph,
                escape_typst_string(label)
            )
        }
        Widget::Radio { label, selected } => {
            let radio_glyph = if *selected {
                "[#circle(radius: 5pt, fill: luma(250), stroke: 1.5pt + luma(70))[#align(center + horizon)[#circle(radius: 2pt, fill: luma(50))]]]"
            } else {
                "[#circle(radius: 5pt, fill: luma(250), stroke: 0.75pt + luma(140))]"
            };
            format!(
                "[#box[#grid(columns: (auto, auto), gutter: 5pt, align: horizon, {}, [#text(size: 9pt, \"{}\")])]]",
                radio_glyph,
                escape_typst_string(label)
            )
        }
        Widget::Droplist(label) => {
            format!(
                "[#box(radius: 3pt, fill: luma(250), stroke: 0.75pt + luma(160), inset: (x: 7pt, y: 5pt), width: 100%)[#grid(columns: (1fr, auto), align: horizon, [#text(size: 9pt, \"{}\")], [#text(size: 7.5pt, fill: luma(100), \"▼\")])]]",
                escape_typst_string(label)
            )
        }
        Widget::Tabs(tabs) => {
            let mut tabs_typst = Vec::new();
            for (idx, tab) in tabs.iter().enumerate() {
                if idx == 0 {
                    tabs_typst.push(format!(
                        "[#box(radius: (top: 3pt), fill: luma(255), stroke: (top: 1.5pt + luma(60), rest: 0.75pt + luma(180)), inset: (x: 8pt, y: 5pt))[#text(weight: \"bold\", size: 9pt, \"{}\")]]",
                        escape_typst_string(tab)
                    ));
                } else {
                    tabs_typst.push(format!(
                        "[#box(radius: (top: 3pt), fill: luma(238), stroke: 0.75pt + luma(195), inset: (x: 8pt, y: 5pt))[#text(fill: luma(100), size: 9pt, \"{}\")]]",
                        escape_typst_string(tab)
                    ));
                }
            }
            format!(
                "[#box(width: 100%, stroke: (bottom: 0.75pt + luma(180)))[#grid(columns: ({}), gutter: 3pt, {})]]",
                vec!["auto"; tabs.len()].join(", "),
                tabs_typst.join(", ")
            )
        }
        Widget::Badge(label) => {
            format!(
                "[#box(radius: 8pt, fill: rgb(\"f1f5f9\"), stroke: 0.5pt + rgb(\"94a3b8\"), inset: (x: 6pt, y: 3pt))[#text(fill: rgb(\"334155\"), size: 8pt, weight: \"bold\", \"{}\")]]",
                escape_typst_string(label)
            )
        }
        Widget::Toggle(on) => {
            if *on {
                "[#box(radius: 7pt, fill: rgb(\"22c55e\"), width: 22pt, height: 12pt, inset: 1.5pt)[#align(right + horizon)[#circle(radius: 4.5pt, fill: white)]]]".to_string()
            } else {
                "[#box(radius: 7pt, fill: luma(200), width: 22pt, height: 12pt, inset: 1.5pt)[#align(left + horizon)[#circle(radius: 4.5pt, fill: white)]]]".to_string()
            }
        }
        Widget::Progress { percent, .. } => {
            let pct = (*percent).min(100);
            format!(
                "[#box(width: 100%)[#grid(columns: (1fr, auto), gutter: 6pt, align: horizon, [#box(radius: 3pt, fill: luma(225), width: 100%, height: 9pt)[#place(top + left)[#box(radius: 3pt, fill: rgb(\"3b82f6\"), width: {}%, height: 9pt)]]], [#text(size: 8pt, fill: luma(80), \"{}%\")])]]",
                pct,
                pct
            )
        }
        Widget::Separator => "[#line(length: 100%, stroke: 0.5pt + luma(200))]".to_string(),
    }
}

pub fn render_wireframe_typst(source: &str) -> Result<String, String> {
    let diag = parse_wireframe(source)?;

    if diag.rows.is_empty() && diag.title.is_none() {
        return Ok("#box[]".to_string());
    }

    let mut typst = String::new();
    writeln!(
        typst,
        "#align(center)[#block(breakable: false, width: 85%)["
    )
    .unwrap();

    // Outer Window Box
    writeln!(
        typst,
        "  #box(radius: 4pt, fill: luma(252), stroke: 0.85pt + luma(170), inset: 0pt, width: 100%, clip: true)["
    )
    .unwrap();

    // Window Header (if window container or title exists)
    if diag.is_window || diag.title.is_some() {
        let title = diag.title.as_deref().unwrap_or("Janela de Interface");
        writeln!(
            typst,
            "    #box(width: 100%, fill: luma(238), stroke: (bottom: 0.75pt + luma(180)), inset: (x: 10pt, y: 7pt))["
        )
        .unwrap();
        writeln!(
            typst,
            "      #grid(columns: (auto, 1fr, auto), align: horizon, [#box[#grid(columns: (auto, auto, auto), gutter: 4pt, [#circle(radius: 3pt, fill: rgb(\"f87171\"))], [#circle(radius: 3pt, fill: rgb(\"facc15\"))], [#circle(radius: 3pt, fill: rgb(\"4ade80\"))])]], [#align(center)[#text(size: 9.5pt, weight: \"bold\", fill: luma(60), \"{}\")]], [])",
            escape_typst_string(title)
        )
        .unwrap();
        writeln!(typst, "    ]").unwrap();
    }

    // Window Body
    writeln!(typst, "    #pad(x: 12pt, top: 10pt, bottom: 12pt)[").unwrap();

    for row in diag.rows {
        match row {
            WireframeRow::Separator => {
                writeln!(
                    typst,
                    "      #v(3pt)#line(length: 100%, stroke: 0.5pt + luma(200))#v(3pt)"
                )
                .unwrap();
            }
            WireframeRow::Tabs(tabs) => {
                writeln!(
                    typst,
                    "      {}#v(6pt)",
                    render_widget_typst(&Widget::Tabs(tabs))
                )
                .unwrap();
            }
            WireframeRow::Cells(cells) => {
                let col_widths = vec!["1fr"; cells.len()].join(", ");
                let mut rendered_cells = Vec::new();
                for c in &cells {
                    rendered_cells.push(render_widget_typst(c));
                }
                writeln!(
                    typst,
                    "      #grid(columns: ({}), gutter: 8pt, align: horizon, {})",
                    col_widths,
                    rendered_cells.join(", ")
                )
                .unwrap();
                writeln!(typst, "      #v(3pt)").unwrap();
            }
        }
    }

    writeln!(typst, "    ]").unwrap();
    writeln!(typst, "  ]").unwrap();
    writeln!(typst, "]]").unwrap();

    Ok(typst)
}

pub fn render_wireframe_svg(source: &str) -> Result<String, String> {
    let _diag = parse_wireframe(source)?;
    Ok(r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 400 200"><rect width="100%" height="100%" rx="4" fill="#f8fafc" stroke="#94a3b8" /><text x="200" y="100" text-anchor="middle" fill="#334155" font-family="sans-serif">Wireframe</text></svg>"##.to_string())
}
