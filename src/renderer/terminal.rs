use colored::*;
use crate::interpreter::value::Value;
use crate::interpreter::OutputItem;

pub struct TerminalRenderer;

impl TerminalRenderer {
    pub fn render_output(items: &[OutputItem]) {
        for item in items {
            match item {
                OutputItem::Text(text) => {
                    println!("{}", text);
                }
                OutputItem::Visual(value) => {
                    Self::render_visual(&value);
                }
            }
        }
    }

    pub fn render_visual(value: &Value) {
        match value {
            Value::Int(n) => Self::render_box(&format!("{}", n), "Int"),
            Value::Float(n) => Self::render_box(&format!("{}", n), "Float"),
            Value::String(s) => Self::render_box(&format!("\"{}\"", s), "String"),
            Value::Bool(b) => Self::render_box_colored(
                &format!("{}", b),
                "Bool",
                if *b { Color::Green } else { Color::Red },
            ),
            Value::Nil => Self::render_box("nil", "Nil"),
            Value::List(items) => Self::render_list(items),
            Value::Struct { name, fields } => Self::render_struct(name, fields),
            Value::Function { name, params, .. } => {
                let param_str = params
                    .iter()
                    .map(|p| {
                        if let Some(ref ty) = p.ty {
                            format!("{}: {}", p.name, ty)
                        } else {
                            p.name.clone()
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(", ");
                Self::render_box(&format!("fn {}({})", name, param_str), "Function");
            }
            _ => {
                Self::render_box(&format!("{}", value), value.type_name());
            }
        }
    }

    fn render_box(content: &str, type_label: &str) {
        let content_len = content.chars().count();
        let label_len = type_label.chars().count() + 2;
        let inner_width = content_len.max(label_len) + 2;

        println!(
            "  {}{}{}",
            "╭".dimmed(),
            "─".repeat(inner_width).dimmed(),
            "╮".dimmed()
        );
        println!(
            "  {} {:<w$}{}",
            "│".dimmed(),
            format!(" {} ", type_label).dimmed(),
            "│".dimmed(),
            w = inner_width - 1
        );
        println!(
            "  {} {:<w$}{}",
            "│".dimmed(),
            content.white().bold(),
            "│".dimmed(),
            w = inner_width - 1
        );
        println!(
            "  {}{}{}",
            "╰".dimmed(),
            "─".repeat(inner_width).dimmed(),
            "╯".dimmed()
        );
    }

    fn render_box_colored(content: &str, type_label: &str, color: Color) {
        let content_len = content.chars().count();
        let label_len = type_label.chars().count() + 2;
        let inner_width = content_len.max(label_len) + 2;

        println!(
            "  {}{}{}",
            "╭".dimmed(),
            "─".repeat(inner_width).dimmed(),
            "╮".dimmed()
        );
        println!(
            "  {} {:<w$}{}",
            "│".dimmed(),
            format!(" {} ", type_label).dimmed(),
            "│".dimmed(),
            w = inner_width - 1
        );
        println!(
            "  {} {:<w$}{}",
            "│".dimmed(),
            content.color(color).bold(),
            "│".dimmed(),
            w = inner_width - 1
        );
        println!(
            "  {}{}{}",
            "╰".dimmed(),
            "─".repeat(inner_width).dimmed(),
            "╯".dimmed()
        );
    }

    fn render_list(items: &[Value]) {
        if items.is_empty() {
            Self::render_box("[]", "List (empty)");
            return;
        }

        let type_name = items[0].type_name();
        let label = format!("List<{}> ({})", type_name, items.len());

        // Table format for structs
        if matches!(&items[0], Value::Struct { .. }) {
            Self::render_struct_table(items);
            return;
        }

        if items.len() <= 10 {
            let items_str: Vec<String> = items.iter().map(|v| format!("{}", v)).collect();
            let content = format!("[{}]", items_str.join(", "));
            Self::render_box(&content, &label);
        } else {
            let first: Vec<String> = items[..3].iter().map(|v| format!("{}", v)).collect();
            let last: Vec<String> = items[items.len() - 3..]
                .iter()
                .map(|v| format!("{}", v))
                .collect();
            let content = format!("[{}, ... , {}]", first.join(", "), last.join(", "));
            Self::render_box(&content, &label);
        }
    }

    fn render_struct(name: &str, fields: &std::collections::HashMap<String, Value>) {
        let mut entries: Vec<(&String, &Value)> = fields.iter().collect();
        entries.sort_by_key(|(k, _)| k.to_string());

        let mut max_key_len = 0;
        let mut max_val_len = 0;
        for (key, val) in &entries {
            max_key_len = max_key_len.max(key.len());
            max_val_len = max_val_len.max(format!("{}", val).len());
        }

        let width = max_key_len + max_val_len + 7;

        println!(
            "  {}{}{}",
            "╭".dimmed(),
            "─".repeat(width).dimmed(),
            "╮".dimmed()
        );
        println!(
            "  {} {:<w$}{}",
            "│".dimmed(),
            format!(" {} ", name).dimmed(),
            "│".dimmed(),
            w = width - 1
        );
        println!(
            "  {}{}{}",
            "├".dimmed(),
            "─".repeat(width).dimmed(),
            "┤".dimmed()
        );

        for (key, val) in &entries {
            let val_str = format!("{}", val);
            println!(
                "  {} {:<kw$} {} {:<vw$} {}",
                "│".dimmed(),
                key.cyan(),
                "│".dimmed(),
                val_str.white(),
                "│".dimmed(),
                kw = max_key_len + 2,
                vw = max_val_len + 2,
            );
        }

        println!(
            "  {}{}{}",
            "╰".dimmed(),
            "─".repeat(width).dimmed(),
            "╯".dimmed()
        );
    }

    fn render_struct_table(items: &[Value]) {
        let field_names: Vec<String> = if let Value::Struct { fields, .. } = &items[0] {
            let mut names: Vec<String> = fields.keys().cloned().collect();
            names.sort();
            names
        } else {
            return;
        };

        let mut col_widths: Vec<usize> = field_names.iter().map(|n| n.len()).collect();
        for item in items {
            if let Value::Struct { fields, .. } = item {
                for (i, name) in field_names.iter().enumerate() {
                    if let Some(val) = fields.get(name) {
                        col_widths[i] = col_widths[i].max(format!("{}", val).len());
                    }
                }
            }
        }

        for w in col_widths.iter_mut() {
            *w += 2;
        }

        // Top border
        print!("  ╭");
        for (i, w) in col_widths.iter().enumerate() {
            print!("{}", "─".repeat(*w));
            if i < col_widths.len() - 1 {
                print!("┬");
            }
        }
        println!("╮");

        // Headers
        print!("  │");
        for (i, name) in field_names.iter().enumerate() {
            print!(" {:<w$}│", name.cyan().bold(), w = col_widths[i] - 1);
        }
        println!();

        // Header separator
        print!("  ├");
        for (i, w) in col_widths.iter().enumerate() {
            print!("{}", "─".repeat(*w));
            if i < col_widths.len() - 1 {
                print!("┼");
            }
        }
        println!("┤");

        // Rows
        for item in items {
            if let Value::Struct { fields, .. } = item {
                print!("  │");
                for (i, name) in field_names.iter().enumerate() {
                    let val = fields
                        .get(name)
                        .map(|v| format!("{}", v))
                        .unwrap_or_default();
                    print!(" {:<w$}│", val, w = col_widths[i] - 1);
                }
                println!();
            }
        }

        // Bottom border
        print!("  ╰");
        for (i, w) in col_widths.iter().enumerate() {
            print!("{}", "─".repeat(*w));
            if i < col_widths.len() - 1 {
                print!("┴");
            }
        }
        println!("╯");
    }

    pub fn render_error(title: &str, message: &str, line: usize, col: usize) {
        let msg_len = message.len();
        let title_len = title.len() + 4;
        let width = msg_len.max(title_len) + 4;

        println!();
        println!(
            "  {}{}{}",
            "╭".red(),
            "─".repeat(width).red(),
            "╮".red()
        );
        println!(
            "  {} {} {:<w$}{}",
            "│".red(),
            "✗".red().bold(),
            title.red().bold(),
            "│".red(),
            w = width - 3
        );
        println!(
            "  {}{}{}",
            "│".red(),
            " ".repeat(width),
            "│".red()
        );
        println!(
            "  {}  {:<w$} {}",
            "│".red(),
            message.white(),
            "│".red(),
            w = width - 2
        );
        if line > 0 {
            let loc = format!("at line {}:{}", line, col);
            println!(
                "  {}  {:<w$} {}",
                "│".red(),
                loc.dimmed(),
                "│".red(),
                w = width - 2
            );
        }
        println!(
            "  {}{}{}",
            "╰".red(),
            "─".repeat(width).red(),
            "╯".red()
        );
        println!();
    }
}