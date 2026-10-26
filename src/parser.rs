#[derive(Debug, Clone, PartialEq)]
pub enum Widget {
    Text(String),
    Button(String),
    TextInput(String),
    Checkbox { label: String, checked: bool },
    Radio { label: String, selected: bool },
    Droplist(String),
    Tabs(Vec<String>),
    Badge(String),
    Toggle(bool),
    Progress { percent: u8, text: Option<String> },
    Separator,
}

#[derive(Debug, Clone, PartialEq)]
pub enum WireframeRow {
    Tabs(Vec<String>),
    Separator,
    Cells(Vec<Widget>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct WireframeDiagram {
    pub is_window: bool,
    pub title: Option<String>,
    pub rows: Vec<WireframeRow>,
}

/// Parses a single cell's textual representation into a `Widget`.
pub fn parse_widget(cell: &str) -> Widget {
    let trimmed = cell.trim();

    if trimmed == "--" || trimmed == "==" || trimmed == "---" {
        return Widget::Separator;
    }

    // Checkbox: [X] Label or [ ] Label
    if (trimmed.starts_with("[X]") || trimmed.starts_with("[x]") || trimmed.starts_with("[ ]"))
        && trimmed.len() >= 3
    {
        let checked = !trimmed.starts_with("[ ]");
        let label = trimmed[3..].trim().to_string();
        return Widget::Checkbox { label, checked };
    }

    // Radio: (X) Label or ( ) Label
    if (trimmed.starts_with("(X)") || trimmed.starts_with("(x)") || trimmed.starts_with("( )"))
        && trimmed.len() >= 3
    {
        let selected = !trimmed.starts_with("( )");
        let label = trimmed[3..].trim().to_string();
        return Widget::Radio { label, selected };
    }

    // Toggle switch: (O) [on] or (!) [off]
    if trimmed == "(O)" || trimmed == "(o)" {
        return Widget::Toggle(true);
    }
    if trimmed == "(!)" {
        return Widget::Toggle(false);
    }

    // Badge: <Label>
    if trimmed.starts_with('<') && trimmed.ends_with('>') && trimmed.len() >= 2 {
        let label = trimmed[1..trimmed.len() - 1].trim().to_string();
        return Widget::Badge(label);
    }

    // Droplist: ^Label^
    if trimmed.starts_with('^') && trimmed.ends_with('^') && trimmed.len() >= 2 {
        let label = trimmed[1..trimmed.len() - 1].trim().to_string();
        return Widget::Droplist(label);
    }

    // Text Input: "Value" or 'Value'
    if (trimmed.starts_with('"') && trimmed.ends_with('"') && trimmed.len() >= 2)
        || (trimmed.starts_with('\'') && trimmed.ends_with('\'') && trimmed.len() >= 2)
    {
        let val = trimmed[1..trimmed.len() - 1].trim().to_string();
        return Widget::TextInput(val);
    }

    // Progress Bar: [====... 80%] or [====....]
    if trimmed.starts_with('[')
        && trimmed.ends_with(']')
        && (trimmed.contains('=') || trimmed.contains('-'))
        && (trimmed.contains('.') || trimmed.contains('%'))
    {
        let inner = trimmed[1..trimmed.len() - 1].trim();
        let percent = if let Some(pct_pos) = inner.find('%') {
            let num_part = inner[..pct_pos]
                .split_whitespace()
                .last()
                .unwrap_or("50")
                .trim_matches(|c: char| !c.is_ascii_digit());
            num_part.parse::<u8>().unwrap_or(50).min(100)
        } else {
            let equals = inner.chars().filter(|&c| c == '=').count();
            let total = inner.chars().filter(|&c| c == '=' || c == '.').count();
            if total > 0 {
                ((equals as f32 / total as f32) * 100.0) as u8
            } else {
                50
            }
        };
        return Widget::Progress {
            percent,
            text: Some(inner.to_string()),
        };
    }

    // Button: [ Label ]
    if trimmed.starts_with('[') && trimmed.ends_with(']') && trimmed.len() >= 2 {
        let label = trimmed[1..trimmed.len() - 1].trim().to_string();
        return Widget::Button(label);
    }

    Widget::Text(trimmed.to_string())
}

pub fn parse_wireframe(source: &str) -> Result<WireframeDiagram, String> {
    let mut clean_lines: Vec<&str> = Vec::new();
    let mut is_window = false;
    let mut title: Option<String> = None;

    for line in source.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with("%%") || t.starts_with("//") {
            continue;
        }

        // Salt Window container opening
        if let Some(rest) = t.strip_prefix("{+").or_else(|| t.strip_prefix('{')) {
            is_window = true;
            let after_brace = rest.trim();
            if !after_brace.is_empty() && after_brace != "}" {
                if after_brace.starts_with('"')
                    && after_brace.ends_with('"')
                    && after_brace.len() >= 2
                {
                    title = Some(after_brace[1..after_brace.len() - 1].trim().to_string());
                } else if let Some(inner) = after_brace.strip_prefix('"') {
                    if let Some(end_quote) = inner.find('"') {
                        title = Some(inner[..end_quote].to_string());
                        let rest_after = inner[end_quote + 1..].trim();
                        if !rest_after.is_empty() && rest_after != "}" {
                            clean_lines.push(rest_after);
                        }
                    }
                } else {
                    clean_lines.push(after_brace);
                }
            }
            continue;
        }

        if t == "}" || t == "}+" {
            continue;
        }

        clean_lines.push(t);
    }

    let mut rows: Vec<WireframeRow> = Vec::new();

    for line in clean_lines {
        let trimmed = line.trim();

        // Check if row is a horizontal divider
        if trimmed == "--" || trimmed == "==" || trimmed == "---" {
            rows.push(WireframeRow::Separator);
            continue;
        }

        // Check if row is Tabs declaration: {/ Geral | Segurança | Notificações }
        if trimmed.starts_with("{/") && trimmed.ends_with('}') {
            let inner = trimmed[2..trimmed.len() - 1].trim();
            let tabs: Vec<String> = inner
                .split('|')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            if !tabs.is_empty() {
                rows.push(WireframeRow::Tabs(tabs));
                continue;
            }
        }

        // Regular grid line: split by |
        let cells: Vec<Widget> = line.split('|').map(parse_widget).collect();
        rows.push(WireframeRow::Cells(cells));
    }

    Ok(WireframeDiagram {
        is_window,
        title,
        rows,
    })
}
