#![forbid(unsafe_code)]

/// Internal renderer-neutral prototype, not an A2UI wire implementation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Component {
    Text(String),
    Metric {
        label: String,
        value: String,
    },
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    Column(Vec<Component>),
}

impl Component {
    pub fn validate(&self, depth: usize) -> bool {
        if depth > 16 {
            return false;
        }
        match self {
            Self::Text(s) => s.len() <= 8192,
            Self::Metric { label, value } => label.len() <= 256 && value.len() <= 256,
            Self::Table { headers, rows } => {
                !headers.is_empty()
                    && headers.len() <= 32
                    && rows.len() <= 1000
                    && headers.iter().all(|s| s.len() <= 256)
                    && rows
                        .iter()
                        .all(|r| r.len() == headers.len() && r.iter().all(|s| s.len() <= 4096))
            }
            Self::Column(children) => {
                children.len() <= 32 && children.iter().all(|c| c.validate(depth + 1))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_malformed_table() {
        assert!(
            !Component::Table {
                headers: vec!["a".into()],
                rows: vec![vec![]]
            }
            .validate(0)
        );
    }
}
