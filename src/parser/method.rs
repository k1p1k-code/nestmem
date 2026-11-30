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
pub enum TypeMethod {
    #[strum(to_string = "CreateItem")]
    CreateItem(String, String, Option<SystemTtl>),
    #[strum(to_string = "GetItem")]
    GetItem(String, TypeGetItem),
    #[strum(to_string = "DeleteItem")]
    DeleteItem(String),
}

#[derive(Debug)]
#[derive(strum_macros::Display)]
pub enum ExecuteReply {
    Created,
    Ok,
    #[strum(to_string = "Data({0})")]
    Data(String),
    #[strum(to_string = "Execute({0:?})")]
    Execute(Vec<ExecuteReply>),
    Unkown,
}

impl TypeMethod {
    pub fn to_method(self) -> Method {
        return Method { mtd: self };
    }

    pub fn parse<'a>(tokens: &mut SplitWhitespace<'a>) -> Result<Self, ErrorToken<'a>> {
        let first_command = tokens.next().ok_or(ErrorToken::Empty)?;
        let obj_as = tokens.next().ok_or(ErrorToken::EmptyArgs("item | group"))?;
        let m = match first_command {
            METHOD_CREATE => match obj_as {
                ITEM => {
                    let key = tokens
                        .next()
                        .ok_or(ErrorToken::EmptyArgs("key"))?
                        .to_string();
                    let value = tokens
                        .next()
                        .ok_or(ErrorToken::EmptyArgs("value"))?
                        .to_string();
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
                        .ok_or(ErrorToken::EmptyArgs("key"))?
                        .to_string();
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
                        .ok_or(ErrorToken::EmptyArgs("key"))?
                        .to_string();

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
    ) -> Result<ExecuteReply, ErrorExecute> {
        let paths = target.get_paths();
        let mut result_data: Vec<ExecuteReply> = vec![];
        for path in paths {
            let mut sw = StorageWalker::from_group(root.clone());
            for point in path {
                sw.cd_str(point)?;
            }

            if !self.required_permission(&user_permissions, sw.clone()) {
                return Err(ErrorExecute::NoPermission(self.to_string()));
            }
            match &self {
                TypeMethod::CreateItem(key, value, ttl) => {
                    let _obj = Object::item(
                        key.clone(),
                        value.clone(),
                        ttl.clone(),
                        Arc::downgrade(&sw.current_dir),
                    )?;
                    info!(key = %key, value = %key, ttl = ?ttl, "New object(item)");
                    result_data.push(ExecuteReply::Created);
                }

                TypeMethod::GetItem(key, typ) => {
                    let obj = sw.current_dir.find_obj_for_key(key.clone())?;
                    info!(key = %key, "Searching for an object by key");
                    let item = match &obj.typ {
                        ObjectType::Item(i) => i,
                        ObjectType::Group(_) => {
                            return Err(ErrorExecute::ErrorType("receive group"));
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
                    result_data.push(ExecuteReply::Data(data));
                }

                TypeMethod::DeleteItem(key) => {
                    let obj = sw.current_dir.find_obj_for_key(key.clone())?;
                    if let ObjectType::Group(_) = &obj.typ{
                        return Err(ErrorExecute::ErrorType("receive group"));
                    }
                    obj.delete()?;
                    result_data.push(ExecuteReply::Ok);
                }

            }
            
        }
        if result_data.is_empty(){
            return Ok(ExecuteReply::Unkown);
        }
        return Ok(ExecuteReply::Execute(result_data));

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

pub struct Method {
    pub mtd: TypeMethod,
}
