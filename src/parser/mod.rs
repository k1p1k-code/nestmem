mod target;
mod method;
use nestmem_core::ErrorNM;
pub use target::{Traget, TypeTraget};
pub use method::{Method, TypeMethod};

pub enum ErrorExecute{
    ErrorNm(ErrorNM)
}

impl From<ErrorNM> for ErrorExecute{
    fn from(value: ErrorNM) -> Self {
        Self::ErrorNm(value)
    }
}


