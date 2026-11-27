use std::str::SplitWhitespace;
use std::sync::Arc;
use nestmem_core::{Group, Object, StorageWalker, SystemTtl};

use crate::parser::{ErrorExecute, target::{TypeTraget}};
use crate::tokenizer::ErrorToken;
use crate::tokens::{method::*, common::*};


pub enum TypeMethod{
    CreateItem(String, String, Option<SystemTtl>),
    GetItem(String)
}

#[derive(strum_macros::Display)]
pub enum ExecuteReply{
    Created,
    Ok,
    Unkown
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
                    let obj_as = tokens.next()
                        .ok_or(ErrorToken::EmptyArgs("item | group"))?.to_string();
                    match obj_as.as_str(){
                        GROUP => {
                            let key = tokens.next()
                                .ok_or(ErrorToken::EmptyArgs("key"))?.to_string();
                            let value = tokens.next()
                                .ok_or(ErrorToken::EmptyArgs("value"))?.to_string();
                            let ttl= tokens
                                .next()
                                .map(|ttl_as| {
                                    let (last_idx, last_char) = ttl_as
                                        .char_indices()
                                        .next_back()
                                        .ok_or(ErrorToken::EmptyArgs("m | s"))?;
                                    let val: u64 = ttl_as[..last_idx]
                                        .parse()
                                        .map_err(|_| ErrorToken::EmptyArgs("invalid number"))?;
                                    match last_char {
                                        'm' => Ok(SystemTtl::new(nestmem_core::TimeTtl::Minutes(val))),
                                        's' => Ok(SystemTtl::new(nestmem_core::TimeTtl::Seconds(val))),
                                        _ => Err(ErrorToken::EmptyArgs("m | s in ttl")),
                                    }
                                })
                                .transpose()?;
                            TypeMethod::CreateItem(key, value, ttl)
                        },
                        GROUP => todo!(),
                        _ => return Err(ErrorToken::InvalidArgs("only item | group"))
                    }
                }  
                METHOD_GET => {
                    let obj_as = tokens.next()
                        .ok_or(ErrorToken::EmptyArgs("item | group"))?;
                    match obj_as {
                        ITEM => {
                            let key = tokens.next()
                                .ok_or(ErrorToken::EmptyArgs("key"))?.to_string();
                            TypeMethod::GetItem(key)
                        }
                        GROUP => todo!(), 
                        _ => return Err(ErrorToken::InvalidArgs("only item | group"))
                    }
                }
                other => return Err(ErrorToken::UnkownToken(other))
            };
        Ok(m)
    }

    pub fn execute(&self, target: TypeTraget, root: Arc<Group>) -> Result<ExecuteReply, ErrorExecute>{
        let paths = target.get_paths();
        for path in paths{
            let mut sw = StorageWalker::from_group(root.clone());
            for point in path{
                sw.cd_str(point)?;
            }
            match self {
                TypeMethod::CreateItem(key,value ,ttl ) => {
                    let _obj = Object::item(key.clone(), value.clone(), ttl.clone(), Arc::downgrade(&sw.current_dir))?;
                    return Ok(ExecuteReply::Created)
                    
                },
                _ => unimplemented!()
            }
        }


        Ok(ExecuteReply::Unkown)
    }
}


pub struct Method{
    pub mtd: TypeMethod
}