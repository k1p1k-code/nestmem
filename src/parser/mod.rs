mod target;
mod method;
use nestmem_core::{ErrorNM, ErrorSW};
pub use target::TypeTraget;
pub use method::TypeMethod;

#[derive(strum_macros::Display)]
pub enum ErrorToken<'a>{
    Empty,
    EmptyArgs(&'a str),
    InvalidArgs(&'a str),
    UnkownToken(&'a str)
}

#[derive(strum_macros::Display)]
pub enum ErrorExecute{
    ErrorNm(ErrorNM),
    ErrorSw(ErrorSW)
}

impl From<ErrorNM> for ErrorExecute{
    fn from(value: ErrorNM) -> Self {
        Self::ErrorNm(value)
    }
}

impl From<ErrorSW> for ErrorExecute{
    fn from(value: ErrorSW) -> Self {
        Self::ErrorSw(value)
    }
}


