use super::protocol::*;
use crate::interpreter::value::Value;
use std::sync::atomic::{AtomicU64, Ordering};

/// Global ID counter for views
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

fn next_view_id() -> ViewId {
    ViewId(NEXT_ID.fetch_add(1, Ordering::SeqCst))
}

/// Builds a ViewNode tree from a Xanadu Value
/// This is what converts your Xanadu code into platform-independent UI
pub struct TreeBuilder {
    callbacks: Vec<(CallbackId, Value)>,
}

impl TreeBuilder {
    pub fn new() -> Self {
        TreeBuilder {
            callbacks: Vec::new(),
        }
    }

    /// Convert a Xanadu Value into a view tree
    pub fn build(&mut self, value: &Value) -> ViewNode {
        match value {
            Value::Int(n) => self.text_node(&format!("{}", n)),
            Value::Float(n) => self.text_node(&format!("{}", n)),
            Value::String(s) => self.text_node(s),
            Value::Bool(b) => self.bool_node(*b),
            Value::Nil => self.text_node("nil"),
            Value::List(items) => self.list_node(items),
            Value::Struct { name, fields } => self.struct_node(name, fields),
            _ => self.text_node(&format!("{}", value)),
        }
    }

    /// Simple text display
    fn text_node(&self, text: &str) -> ViewNode {
        ViewNode {
            id: next_view_id(),
            kind: ViewKind::Text,
            props: vec![Property::Text(text.to_string())],
            children: vec![],
        }
    }

    /// Bool as a colored badge
    fn bool_node(&self, value: bool) -> ViewNode {
        ViewNode {
            id: next_view_id(),
            kind: ViewKind::Badge,
            props: vec![
                Property::Text(format!("{}", value)),
                Property::BackgroundColor(if value { Color::GREEN } else { Color::RED }),
                Property::TextColor(Color::WHITE),
            ],
            children: vec![],
        }
    }

    /// List as a column of items
    fn list_node(&mut self, items: &[Value]) -> ViewNode {
        // Check if it's a list of structs → table
        if !items.is_empty() && matches!(&items[0], Value::Struct { .. }) {
            return self.table_node(items);
        }

        let children: Vec<ViewNode> = items.iter().map(|item| self.build(item)).collect();

        ViewNode {
            id: next_view_id(),
            kind: ViewKind::List,
            props: vec![],
            children,
        }
    }

    /// Struct as a card with fields
    fn struct_node(
        &mut self,
        name: &str,
        fields: &std::collections::HashMap<String, Value>,
    ) -> ViewNode {
        let mut rows: Vec<ViewNode> = Vec::new();
        let mut keys: Vec<&String> = fields.keys().collect();
        keys.sort();

        for key in keys {
            let value = &fields[key];
            let row = ViewNode {
                id: next_view_id(),
                kind: ViewKind::Row,
                props: vec![Property::Gap(8.0)],
                children: vec![
                    ViewNode {
                        id: next_view_id(),
                        kind: ViewKind::Text,
                        props: vec![
                            Property::Text(key.clone()),
                            Property::FontWeight(FontWeight::Bold),
                            Property::TextColor(Color::GRAY),
                        ],
                        children: vec![],
                    },
                    self.build(value),
                ],
            };
            rows.push(row);
        }

        ViewNode {
            id: next_view_id(),
            kind: ViewKind::Card,
            props: vec![
                Property::Text(name.to_string()),
                Property::Padding(Spacing::all(16.0)),
            ],
            children: rows,
        }
    }

    /// List of structs as a table
    fn table_node(&mut self, items: &[Value]) -> ViewNode {
        // Get column names from first struct
        let columns: Vec<String> = if let Value::Struct { fields, .. } = &items[0] {
            let mut names: Vec<String> = fields.keys().cloned().collect();
            names.sort();
            names
        } else {
            return self.text_node("<invalid table>");
        };

        // Header row
        let header = ViewNode {
            id: next_view_id(),
            kind: ViewKind::Row,
            props: vec![
                Property::BackgroundColor(Color::rgb(240, 240, 240)),
                Property::Padding(Spacing::xy(8.0, 4.0)),
            ],
            children: columns
                .iter()
                .map(|col| ViewNode {
                    id: next_view_id(),
                    kind: ViewKind::Text,
                    props: vec![
                        Property::Text(col.clone()),
                        Property::FontWeight(FontWeight::Bold),
                        Property::Flex(1.0),
                    ],
                    children: vec![],
                })
                .collect(),
        };

        // Data rows
        let mut rows = vec![header];
        for item in items {
            if let Value::Struct { fields, .. } = item {
                let row = ViewNode {
                    id: next_view_id(),
                    kind: ViewKind::Row,
                    props: vec![Property::Padding(Spacing::xy(8.0, 4.0))],
                    children: columns
                        .iter()
                        .map(|col| {
                            let val = fields
                                .get(col)
                                .cloned()
                                .unwrap_or(Value::Nil);
                            let mut node = self.build(&val);
                            node.props.push(Property::Flex(1.0));
                            node
                        })
                        .collect(),
                };
                rows.push(row);
            }
        }

        ViewNode {
            id: next_view_id(),
            kind: ViewKind::Table,
            props: vec![],
            children: rows,
        }
    }

    /// Get registered callbacks
    pub fn callbacks(&self) -> &[(CallbackId, Value)] {
        &self.callbacks
    }
}