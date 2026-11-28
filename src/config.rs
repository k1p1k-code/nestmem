use nestmem_core::GroupTtlPolicy;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
pub struct InitConfig {
    pub port: u16,
    pub users: Vec<UsersConfig>,
    pub initial_groups: Vec<GroupConfig>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct GroupConfig {
    pub name: String,
    pub allowed_group: bool,
    pub ttl_policy: GroupTtlPolicy,
    pub groups: Option<Vec<GroupConfig>>,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct UsersConfig {
    pub username: String,
    pub password: String,
}

#[test]
fn test_config() {
    let d = "
users:
  - username: service-notify
    password: 1111
  - username: service-message
    password: 1111

initial_groups:
  - name: notify
    allowed_group: true
    ttl_policy: LazyItemTtl
    groups:
    - name: android
      allowed_group: false
      ttl_policy: LazyItemTtl
          
  - name: service-message
    allowed_group: false
    ttl_policy:
      PeriodicScheduled:
        time:
          Minutes: 10
";
    let _config: InitConfig = serde_saphyr::from_str(&d).unwrap();
}
