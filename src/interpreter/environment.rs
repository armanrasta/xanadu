use std::collections::HashMap;
use super::value::Value;

/// Variable environment with scope chain
#[derive(Debug, Clone)]
pub struct Environment {
    scopes: Vec<HashMap<String, (Value, bool)>>, // (value, is_mutable)
}

impl Environment {
    pub fn new() -> Self {
        let mut env = Environment {
            scopes: vec![HashMap::new()],
        };
        env.register_builtins();
        env
    }

    fn register_builtins(&mut self) {
        // Register built-in functions
        let builtins = vec![
            "println", "print", "show", "len", "push", "pop",
            "type_of", "to_string", "to_int", "to_float",
            "range", "enumerate", "map", "filter", "reduce",
            "sum", "min", "max", "abs", "sqrt",
            "read_line", "read_file", "write_file",
        ];

        for name in builtins {
            self.define(name.to_string(), Value::BuiltIn(name.to_string()), false);
        }
    }

    pub fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    pub fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    pub fn define(&mut self, name: String, value: Value, mutable: bool) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name, (value, mutable));
        }
    }

    pub fn get(&self, name: &str) -> Option<&Value> {
        for scope in self.scopes.iter().rev() {
            if let Some((value, _)) = scope.get(name) {
                return Some(value);
            }
        }
        None
    }

    pub fn set(&mut self, name: &str, value: Value) -> Result<(), String> {
        for scope in self.scopes.iter_mut().rev() {
            if let Some((existing, mutable)) = scope.get_mut(name) {
                if !*mutable {
                    return Err(format!("Cannot reassign immutable variable '{}'", name));
                }
                *existing = value;
                return Ok(());
            }
        }
        Err(format!("Undefined variable '{}'", name))
    }
}