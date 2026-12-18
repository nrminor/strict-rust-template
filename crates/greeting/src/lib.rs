//! A greeting for a named recipient.
//!
//! ```
//! assert_eq!(greeting::greet(""), None);
//! ```

/// Greet `name`, returning `None` for an empty name.
///
/// ```
/// use greeting::greet;
///
/// assert_eq!(greet("Ada").as_deref(), Some("Hello, Ada!"));
/// ```
#[must_use]
pub fn greet(name: &str) -> Option<String> {
    (!name.is_empty()).then(|| format!("Hello, {name}!"))
}
