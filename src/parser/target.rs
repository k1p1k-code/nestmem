use super::ErrorToken;
use crate::tokens::traget::*;
use std::str::SplitWhitespace;

pub enum TypeTraget<'a> {
    In(&'a str),
    Select(Vec<&'a str>),
}

impl <'a>TypeTraget <'a> {
    pub fn parse(tokens: &mut SplitWhitespace<'a>) -> Result<Self, ErrorToken<'a>> {
        let first_command = tokens.next().ok_or(ErrorToken::Empty)?;
        let m = match first_command {
            TARGET_IN => {
                let path = tokens
                    .next()
                    .ok_or(ErrorToken::EmptyArgs("in"))?;
                TypeTraget::In(path)
            }
            TARGET_SELECT => {
                let raw_paths = tokens.next().ok_or(ErrorToken::EmptyArgs("select"))?;
                let paths: Vec<&'a str> = raw_paths
                    .split(',')
                    .filter(|s| !s.is_empty())
                    .collect();
                
                if paths.is_empty() {
                    return Err(ErrorToken::EmptyArgs("select"));
                }
                TypeTraget::Select(paths)
            }
            other => return Err(ErrorToken::UnkownToken(other)),
        };
        Ok(m)
    }

    pub fn get_paths(&self) -> Vec<Vec<&str>> {
        match self {
            TypeTraget::In(arg) => {
                let segments = arg.split('/').filter(|s| !s.is_empty()).collect();
                vec![segments]
            }
            TypeTraget::Select(args) => args
                .iter()
                .map(|f| f.split('/').filter(|s| !s.is_empty()).collect())
                .collect(),
        }
    }
}
