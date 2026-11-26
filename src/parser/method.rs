use std::str::SplitWhitespace;
use std::sync::Arc;
use nestmem_core::Group;

use crate::parser::{ErrorExecute, target::{TypeTraget}};
use crate::tokenizer::ErrorToken;
use crate::tokens::Method::*;


pub enum TypeMethod{
    Create(String),
    Get(String)
}

impl TypeMethod {
    pub fn to_method(self) -> Method {
        return Method { mtd: self };
    }

    pub fn parse<'a>(tokens: &mut SplitWhitespace<'a>) -> Result<Self, ErrorToken<'a>>{
        let first_command = tokens.next()
            .ok_or(ErrorToken::Empty)?;
        let m = match first_command {
                METHOD_CREATE => {
                    let n = tokens.next()
                        .ok_or(ErrorToken::EmptyArgs("create"))?.to_string();
                    TypeMethod::Create(n)
                }  
                METHOD_GET => {
                    let n = tokens.next()
                        .ok_or(ErrorToken::EmptyArgs("create"))?.to_string();
                    TypeMethod::Create(n)
                }
                other => return Err(ErrorToken::UnkownToken(other))
            };
        Ok(m)
    }

    pub fn execute(&self, target: TypeTraget, root: Arc<Group>) -> Result<impl ToString, ErrorExecute>{
        let t = match self {
            TypeMethod::Get(n) => {
                let paths = target.get_paths();
                unimplemented!()
            }
            _ => todo!()
        };
        Ok(t)
    }
}


pub struct Method{
    pub mtd: TypeMethod
}