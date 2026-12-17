//! JSON formatting. No UI types in here, so it can be tested on its own.

use serde_json::{Error, Value};

/// Re-indents `input` with two spaces, keeping key order and number precision.
pub fn prettify(input: &str) -> Result<String, Error> {
    let value: Value = serde_json::from_str(input)?;
    serde_json::to_string_pretty(&value)
}

/// Strips all insignificant whitespace from `input`.
pub fn minify(input: &str) -> Result<String, Error> {
    let value: Value = serde_json::from_str(input)?;
    serde_json::to_string(&value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prettify_indents_and_keeps_key_order() {
        let out = prettify(r#"{"b":1,"a":[true,null]}"#).unwrap();
        assert_eq!(
            out,
            "{\n  \"b\": 1,\n  \"a\": [\n    true,\n    null\n  ]\n}"
        );
    }

    #[test]
    fn minify_strips_whitespace() {
        let out = minify("{ \"b\" : 1,\n \"a\" : \"x y\" }").unwrap();
        assert_eq!(out, r#"{"b":1,"a":"x y"}"#);
    }

    #[test]
    fn large_numbers_keep_their_digits() {
        let input = "[12345678901234567890123,0.12345678901234567890123]";
        assert_eq!(minify(input).unwrap(), input);
    }

    #[test]
    fn errors_report_line_and_column() {
        let err = prettify("{\n  \"a\": oops\n}").unwrap_err();
        assert_eq!(err.line(), 2);
        assert!(err.column() > 0);
    }

    #[test]
    fn empty_input_is_an_error() {
        assert!(prettify("").is_err());
    }
}
