mod method;
mod target;
pub use method::{TypeMethod, Execute};
use nestmem_core::{ErrorNM, ErrorSW};
pub use target::TypeTraget;

#[derive(strum_macros::Display)]
pub enum ErrorToken<'a> {
    Empty,
    #[strum(to_string = "EmptyArgs({0})")]
    EmptyArgs(&'a str),
    #[strum(to_string = "InvalidArgs({0})")]
    InvalidArgs(&'a str),
    #[strum(to_string = "UnkownToken({0})")]
    UnkownToken(&'a str),
}

#[derive(Debug)]
#[derive(strum_macros::Display)]
pub enum ErrorExecute {
    ErrorType(&'static str),
    #[strum(to_string = "ErrorNM({0})")]
    ErrorNM(ErrorNM),
    #[strum(to_string = "ErrorSW({0})")]
    ErrorSW(ErrorSW),
    #[strum(to_string = "NoPermission({0})")]
    NoPermission(String),
}

impl From<ErrorNM> for ErrorExecute {
    fn from(value: ErrorNM) -> Self {
        Self::ErrorNM(value)
    }
}

impl From<ErrorSW> for ErrorExecute {
    fn from(value: ErrorSW) -> Self {
        match value{
            ErrorSW::ErrorNM(enm) => Self::ErrorNM(enm),
            _ => Self::ErrorSW(value)
        }
        
    }
}
