#![forbid(unsafe_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Risk {
    ReadOnly,
    Mutating,
    Destructive,
}

pub fn allowed(risk: Risk) -> bool {
    matches!(risk, Risk::ReadOnly)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fails_closed_for_writes() {
        assert!(allowed(Risk::ReadOnly));
        assert!(!allowed(Risk::Mutating));
        assert!(!allowed(Risk::Destructive));
    }
}
