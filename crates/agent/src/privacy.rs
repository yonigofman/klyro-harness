use super::Failure;

/// Account for raw bytes and any expansion caused by redaction before emitting data.
pub(super) struct Budget(pub usize);

impl Budget {
    pub fn take(&mut self, bytes: usize) -> Result<(), Failure> {
        self.0 = self.0.checked_sub(bytes).ok_or(Failure::Size)?;
        Ok(())
    }

    pub fn text<'a>(&mut self, raw: &'a str) -> Result<&'a str, Failure> {
        self.take(raw.len())?;
        let clean = redact(raw);
        self.take(clean.len().saturating_sub(raw.len()))?;
        Ok(clean)
    }
}

/// Suppress the whole value on a credential marker. This conservative filter is
/// defense in depth. The network adapter additionally accepts only the built-in demo.
pub(super) fn redact(text: &str) -> &str {
    let lower = text.to_ascii_lowercase();
    let markers = [
        "authorization:",
        "bearer ",
        "password",
        "api_key",
        "apikey",
        "api-key",
        "access_token",
        "access-token",
        "token=",
        "token:",
        "secret",
        "private key",
        "client-key-data",
        "client-certificate-data",
        "sk-",
        "ghp_",
        "github_pat_",
        "akia",
    ];
    if markers.iter().any(|marker| lower.contains(marker)) {
        "[redacted]"
    } else {
        text
    }
}
