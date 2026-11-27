use std::str::SplitWhitespace;
use crate::tokenizer::ErrorToken;
use crate::tokens::traget::*;

pub enum TypeTraget{
    In(String),
    Select(Vec<String>)
}

impl TypeTraget {
    pub fn to_target(self) -> Traget {
        return Traget { op: self };
    }

    pub fn parse<'a>(tokens: &mut SplitWhitespace<'a>) -> Result<Self, ErrorToken<'a>>{
        let first_command = tokens.next()
            .ok_or(ErrorToken::Empty)?;
        let m = match first_command {
                TARGET_IN => {
                    let path = tokens.next()
                        .ok_or(ErrorToken::EmptyArgs("in"))?.to_string();
                    TypeTraget::In(path)
                }  
                TARGET_SELECT => {
                    let raw_paths = tokens
                        .next()
                        .ok_or(ErrorToken::EmptyArgs("select"))?;
                    let paths: Vec<String> = raw_paths
                        .split(',')
                        .filter(|s| !s.is_empty())
                        .map(String::from)
                        .collect();
                    if paths.is_empty() {
                        return Err(ErrorToken::EmptyArgs("select"));
                    }
                    TypeTraget::Select(paths)
                }
                other => return Err(ErrorToken::UnkownToken(other))
            };
        Ok(m)
    }

    pub fn get_paths(&self) -> Vec<Vec<&str>> {
        match self {
            TypeTraget::In(arg) => {
                let segments = arg
                    .split('/')
                    .filter(|s| !s.is_empty())
                    .collect();
                vec![segments] 
            }
            TypeTraget::Select(args) => args
                .iter()
                .map(|f| {
                    f.split('/')
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .collect(),
        }
    }


}

pub struct Traget{
    pub op: TypeTraget
}

