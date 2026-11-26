use crate::parser::TypeTraget;

pub enum ErrorToken<'a>{
    Empty,
    EmptyArgs(&'a str),
    InvalidArgs(&'a str),
    UnkownToken(&'a str)
}

pub fn tokenizer<'a>(input: &'a str) -> Result<(), ErrorToken<'a>>{
    let mut tokens = input.split_whitespace();
    let target = TypeTraget::parse(&mut tokens)?;

    return Ok(());
}