use nestmem_core::GroupTtlPolicy;
use serde::{Deserialize, Serialize};


pub struct InitConfig{
    pub group_start: Vec<GroupConfig>
}

#[derive(Debug, Deserialize, Serialize)]
pub struct GroupConfig {
    pub name: String,
    pub allowed_group: bool,
    pub group_ttl_policy: GroupTtlPolicy,
}


