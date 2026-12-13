#![doc = include_str!("../README.md")]

pub use code::*;
pub use report::*;
pub use severity::*;
pub use style::*;

mod code;
mod report;
mod severity;
mod style;

#[cfg(test)]
mod tests {
    use crate::{Code, Entry, Properties, Report, Severity, Style, TokenInfo};
    use std::error::Error;

    fn assert_send_sync<T: Send + Sync>() {}
    fn assert_static_error<T: Error + Send + Sync + 'static>() {}

    #[test]
    fn public_types_are_send_and_sync() {
        assert_send_sync::<Severity>();
        assert_send_sync::<Style>();
        assert_send_sync::<Code>();
        assert_send_sync::<Entry>();
        assert_send_sync::<Properties>();
        assert_send_sync::<TokenInfo<'_>>();
        assert_send_sync::<Report>();
        assert_static_error::<Report>();
    }
}
