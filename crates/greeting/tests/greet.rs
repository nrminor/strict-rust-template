//! Public behavior of the greeting library.

use greeting::greet;
use proptest::test_runner::{Config, FileFailurePersistence};
use proptest::{prop_assert_eq, proptest};

#[test]
fn greets_the_named_recipient() {
    assert_eq!(greet("Ada").as_deref(), Some("Hello, Ada!"));
}

#[test]
fn rejects_an_empty_name() {
    assert_eq!(greet(""), None);
}

proptest! {
    #![proptest_config(Config::with_failure_persistence(
        FileFailurePersistence::WithSource("proptest-regressions"),
    ))]

    #[test]
    fn preserves_nonempty_unicode_names(name in "(?s).+") {
        let greeting = greet(&name);
        let recipient = greeting
            .as_deref()
            .and_then(|text| text.strip_prefix("Hello, "))
            .and_then(|text| text.strip_suffix('!'));

        prop_assert_eq!(recipient, Some(name.as_str()));
    }
}
