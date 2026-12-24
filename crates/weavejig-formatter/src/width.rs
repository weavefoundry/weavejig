//! How wide text is.

/// The columns `text` takes: one for each UTF-16 code unit, as
/// google-java-format counts, so that an emoji takes two.
pub(crate) fn width(text: &str) -> usize {
    if text.is_ascii() {
        text.len()
    } else {
        text.encode_utf16().count()
    }
}
