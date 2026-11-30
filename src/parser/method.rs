use nestmem_core::{Group, Object, ObjectType, StorageWalker, SystemTtl};
use std::str::SplitWhitespace;
use std::sync::Arc;
use tracing::info;

use super::ErrorToken;
use crate::config::{PermissionsGroups, UserPermissions};
use crate::parser::{ErrorExecute, target::TypeTraget};
use crate::tokens::{common::*, method::*};

pub enum TypeGetItem {
    Ttl,
    Value,
}

#[derive(strum_macros::Display)]
pub enum TypeMethod<'a> {
    #[strum(to_string = "CreateItem")]
    CreateItem(&'a str, &'a str, Option<SystemTtl>),
    #[strum(to_string = "GetItem")]
    GetItem(&'a str, TypeGetItem),
    #[strum(to_string = "DeleteItem")]
    DeleteItem(&'a str),
}

#[derive(Debug)]
#[derive(strum_macros::Display)]
pub enum ExecuteReply {
    Created,
    Ok,
    #[strum(to_string = "Data({0})")]
    Data(String),
    Unkown,
}

#[derive(Debug)]
#[derive(strum_macros::Display)]
pub enum Execute{
    #[strum(to_string = "Reply({0:?})")]
    Reply(ExecuteReply),
    #[strum(to_string = "Error({0:?})")]
    Error(ErrorExecute)
}

impl <'a> TypeMethod <'a>{
    pub fn parse(tokens: &mut SplitWhitespace<'a>) -> Result<Self, ErrorToken<'a>> {
        let first_command = tokens.next().ok_or(ErrorToken::Empty)?;
        let obj_as = tokens.next().ok_or(ErrorToken::EmptyArgs("item | group"))?;
        let m = match first_command {
            METHOD_CREATE => match obj_as {
                ITEM => {
                    let key = tokens
                        .next()
                        .ok_or(ErrorToken::EmptyArgs("key"))?;
                    let value = tokens
                        .next()
                        .ok_or(ErrorToken::EmptyArgs("value"))?;
                    let ttl = tokens
                        .next()
                        .map(|ttl_as| {
                            if ttl_as == "none" {
                                return Ok(None);
                            }
                            let (last_idx, last_char) = ttl_as
                                .char_indices()
                                .next_back()
                                .ok_or(ErrorToken::EmptyArgs("m | s"))?;
                            let val: u64 = ttl_as[..last_idx]
                                .parse()
                                .map_err(|_| ErrorToken::EmptyArgs("invalid number"))?;
                            match last_char {
                                'm' => {
                                    Ok(Some(SystemTtl::new(nestmem_core::TimeTtl::Minutes(val))))
                                }
                                's' => {
                                    Ok(Some(SystemTtl::new(nestmem_core::TimeTtl::Seconds(val))))
                                }
                                _ => Err(ErrorToken::InvalidArgs("m | s in ttl")),
                            }
                        })
                        .transpose()?
                        .flatten();
                    TypeMethod::CreateItem(key, value, ttl)
                }
                GROUP => todo!(),
                _ => return Err(ErrorToken::InvalidArgs("only item | group")),
            },
            METHOD_GET => match obj_as {
                ITEM => {
                    let key = tokens
                        .next()
                        .ok_or(ErrorToken::EmptyArgs("key"))?;
                    let typ = match tokens.next().ok_or(ErrorToken::EmptyArgs("ttl | value"))? {
                        "value" => TypeGetItem::Value,
                        "ttl" => TypeGetItem::Ttl,
                        _ => return Err(ErrorToken::InvalidArgs("only value | ttl")),
                    };
                    TypeMethod::GetItem(key, typ)
                }
                GROUP => todo!(),
                _ => return Err(ErrorToken::InvalidArgs("only item | group")),
            },

            METHOD_DELETE => match obj_as {
                ITEM => {
                    let key = tokens
                        .next()
                        .ok_or(ErrorToken::EmptyArgs("key"))?;

                    TypeMethod::DeleteItem(key)
                }
                GROUP => todo!(),
                _ => return Err(ErrorToken::InvalidArgs("only item | group")),
            },

            other => return Err(ErrorToken::UnkownToken(other)),
        };
        Ok(m)
    }

    pub fn execute(
        self,
        target: TypeTraget,
        root: Arc<Group>,
        user_permissions: Arc<UserPermissions>,
    ) -> Vec<Execute> {
        let paths = target.get_paths();
        let mut result_data: Vec<Execute> = Vec::with_capacity(paths.len());
        for path in paths {
            let mut sw = StorageWalker::from_group(root.clone());
            let mut point_last: Option<&str> = None;
            let mut suc_cd = true;
            for point in path {
                match sw.cd_str(point){
                    Ok(_) => {},
                    Err(e) => {
                        result_data.push(Execute::Error(ErrorExecute::ErrorSW(e)));
                        suc_cd = false;
                        break;
                    }
                };
                point_last = Some(point);
            }
            
            if !suc_cd{
                break;
            }

            let current_dir = sw.current_dir.clone();
            if !self.required_permission(&user_permissions, sw) {
                result_data.push(Execute::Error(ErrorExecute::NoPermission(format!("in {:?} | {}", point_last, self))));
                continue;
            }
            
            match &self {
                TypeMethod::CreateItem(key, value, ttl) => {
                    match Object::item(
                        *key,
                        *value,
                        ttl.clone(),
                        Arc::downgrade(&current_dir),
                    ){
                        Ok(_) => {},
                        Err(e) => {
                            result_data.push(Execute::Error(ErrorExecute::ErrorNM(e)));
                            continue;
                        }
                    }
                    info!(key = %key, value = %value, ttl = ?ttl, "New object(item)");
                    result_data.push(Execute::Reply(ExecuteReply::Created));
                }

                TypeMethod::GetItem(key, typ) => {
                    let obj = match current_dir.find_obj_for_key(*key){
                        Ok(o) => o,
                        Err(e) =>  {
                            result_data.push(Execute::Error(ErrorExecute::ErrorNM(e)));
                            continue;
                        }
                    };
                    info!(key = %key, "Searching for an object by key");
                    let item = match &obj.typ {
                        ObjectType::Item(i) => i,
                        ObjectType::Group(_) => {
                            result_data.push(Execute::Error(ErrorExecute::ErrorType("receive group")));
                            continue;
                        }
                    };
                    let data = match typ {
                        TypeGetItem::Value => item.get_value(),
                        TypeGetItem::Ttl => match item.get_ttl() {
                            Some(st) => {
                                format!("{}s", st.remaining_secs())
                            }
                            None => "None".to_string(),
                        },
                    };
                    result_data.push(Execute::Reply(ExecuteReply::Data(data)));
                }

                TypeMethod::DeleteItem(key) => {
                    let obj = match current_dir.find_obj_for_key(*key){
                        Ok(o) => o,
                        Err(e) => {
                            result_data.push(Execute::Error(ErrorExecute::ErrorNM(e)));
                            continue;
                        }
                    };
                    if let ObjectType::Group(_) = &obj.typ{
                        result_data.push(Execute::Error(ErrorExecute::ErrorType("receive group")));
                        continue;
                    }
                    match obj.delete(){
                        Ok(_) => result_data.push(Execute::Reply(ExecuteReply::Ok)),
                        Err(e) => result_data.push(Execute::Error(ErrorExecute::ErrorNM(e))),
                    }
                    
                }

            }
            
        }

        result_data

    }

    fn required_permission(
        &self,
        user_permissions: &UserPermissions,
        mut storage_walker: StorageWalker,
    ) -> bool {
        let perm = match self {
            TypeMethod::CreateItem(_, _, _) => PermissionsGroups::CreateItem,
            TypeMethod::GetItem(_, _) => PermissionsGroups::GetItem,
            TypeMethod::DeleteItem(_) => PermissionsGroups::DeleteItem,
        };

        loop {
            match user_permissions.has_permission(storage_walker.current_dir.clone(), perm.clone())
            {
                Some(allowed) => return allowed,
                None => {
                    if storage_walker.up().is_err() {
                        return false;
                    }
                }
            }
        }
    }
}

