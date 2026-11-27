mod target;
mod method;
use nestmem_core::{ErrorNM, ErrorSW};
pub use target::{Traget, TypeTraget};
pub use method::{Method, TypeMethod};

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


