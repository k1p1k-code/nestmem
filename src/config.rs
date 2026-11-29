use std::{
    cell::RefCell,
    collections::{HashMap, HashSet},
    hash::{Hash, Hasher},
    sync::Arc,
};

use nestmem_core::{Group, GroupTtlPolicy, Object};
use serde::{Deserialize, Deserializer, de};
use tracing::info;

thread_local! {
    static GROUP_REGISTRY: RefCell<HashMap<String, Arc<Group>>> = RefCell::new(HashMap::new());
}

#[derive(Debug, Clone)]
pub struct GroupKey(pub Arc<Group>);

impl PartialEq for GroupKey {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}
impl Eq for GroupKey {}

impl Hash for GroupKey {
    fn hash<H: Hasher>(&self, state: &mut H) {
        Arc::as_ptr(&self.0).hash(state);
    }
}

#[derive(Debug, Deserialize)]
pub struct InitConfig {
    pub port: u16,
    pub users: Arc<[Arc<UserConfig>]>,
    pub initial_groups: Vec<GroupConfig>,
}

#[derive(Debug, Deserialize)]
pub struct GroupConfig {
    pub name: String,
    pub ttl_policy: GroupTtlPolicy,
    pub groups: Option<Vec<GroupConfig>>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct UserConfig {
    pub username: String,
    pub password: String,
    pub permissions: Arc<UserPermissions>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct UserPermissions {
    #[serde(deserialize_with = "deserialize_allowed_groups_map")]
    pub allowed_groups: HashMap<GroupKey, AllowedGroups>,
}

#[derive(Debug, Deserialize, Clone)]
pub struct AllowedGroups {
    #[serde(deserialize_with = "deserialize_group")]
    pub group: Arc<Group>,
    #[serde(deserialize_with = "deserialize_unique_permissions")]
    pub permissions_groups: HashSet<PermissionsGroups>,
}

#[derive(Debug, Deserialize, Clone, PartialEq, Eq, Hash)]
pub enum PermissionsGroups {
    GetItem,
    CreateItem,
}

impl InitConfig {
    pub fn from_yaml(yaml: &str, root_group: Arc<Group>) -> anyhow::Result<Self> {
        #[derive(Deserialize)]
        struct OnlyGroups {
            initial_groups: Vec<GroupConfig>,
        }
        let only_groups: OnlyGroups = serde_saphyr::from_str(yaml)?;
        fn build_groups(
            groups: Vec<GroupConfig>,
            work_group: Arc<Group>,
            prefix: &str,
            map: &mut HashMap<String, Arc<Group>>,
        ) -> anyhow::Result<()> {
            for group in groups {
                let path = if prefix.is_empty() {
                    group.name.clone()
                } else {
                    format!("{}/{}", prefix, group.name)
                };

                let obj_group = match Object::group(
                    group.name.clone(),
                    group.ttl_policy,
                    Arc::downgrade(&work_group),
                ) {
                    Ok(g) => g,
                    Err(e) => {
                        anyhow::bail!("Error create group {}: {:?}", group.name, e);
                    }
                };
                info!(group =% path.clone(), "Group created (initial_groups)");
                map.insert(path.clone(), obj_group.clone());

                if let Some(subgroups) = group.groups {
                    build_groups(subgroups, obj_group, &path, map)?;
                }
            }
            Ok(())
        }

        let mut map = HashMap::new();
        build_groups(only_groups.initial_groups, root_group, "", &mut map)?;
        GROUP_REGISTRY.with(|reg| *reg.borrow_mut() = map);
        let result = serde_saphyr::from_str(yaml);
        GROUP_REGISTRY.with(|reg| reg.borrow_mut().clear());

        Ok(result?)
    }
}

impl UserPermissions {
    pub fn has_permission(
        &self,
        group: Arc<Group>,
        permission: PermissionsGroups,
    ) -> Option<bool> {
        self.allowed_groups
            .get(&GroupKey(group))
            .map(|allowed| allowed.permissions_groups.contains(&permission))
    }
}

fn deserialize_group<'de, D>(deserializer: D) -> Result<Arc<Group>, D::Error>
where
    D: Deserializer<'de>,
{
    let path = String::deserialize(deserializer)?;
    GROUP_REGISTRY.with(|reg| {
        reg.borrow().get(&path).cloned().ok_or_else(|| {
            de::Error::custom(format!("Group '{}' not found in initial_groups", path))
        })
    })
}

fn deserialize_allowed_groups_map<'de, D>(
    deserializer: D,
) -> Result<HashMap<GroupKey, AllowedGroups>, D::Error>
where
    D: Deserializer<'de>,
{
    let items = Vec::<AllowedGroups>::deserialize(deserializer)?;
    let mut map = HashMap::with_capacity(items.len());

    for item in items {
        let key = GroupKey(Arc::clone(&item.group));
        if map.insert(key, item).is_some() {
            return Err(de::Error::custom(
                "Duplicate group configuration in AllowedGroups for the same user",
            ));
        }
    }

    Ok(map)
}

fn deserialize_unique_permissions<'de, D>(
    deserializer: D,
) -> Result<HashSet<PermissionsGroups>, D::Error>
where
    D: Deserializer<'de>,
{
    let items = Vec::<PermissionsGroups>::deserialize(deserializer)?;
    let mut set = HashSet::with_capacity(items.len());

    for item in items {
        if !set.insert(item.clone()) {
            return Err(de::Error::custom(format!(
                "Duplicate permission '{:?}' in PermissionsGroups",
                item
            )));
        }
    }

    Ok(set)
}

#[test]
fn test_config() {
    use nestmem_core::{NestMem, NoCleaner};
    let d = r#"
port: 2314
users:
  - username: service-notify
    password: "1111"
    permissions:
      allowed_groups:
        - group: notify
          permissions_groups:
            - GetItem
            - CreateItem
      
  - username: service-message
    password: "1111"
    permissions:
      allowed_groups:
        - group: message        
          permissions_groups:    
            - GetItem
            - CreateItem
        - group: notify/android  
          permissions_groups:    
            - CreateItem
              
initial_groups:
  - name: notify
    allowed_group: true
    ttl_policy: LazyItemTtl
    groups:
    - name: android
      ttl_policy: LazyItemTtl
          
  - name: message
    ttl_policy:
      PeriodicScheduled:
        time:
          Minutes: 10
"#;
    let nestmem_core: NestMem<NoCleaner> = NestMem::new();
    let _config: InitConfig = InitConfig::from_yaml(d, nestmem_core.root).unwrap();
}
