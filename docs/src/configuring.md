# Configuring

In the Setup section we launched our application on an example, but now we will configure our own

The entire configuration takes place in a text file using [YAML](https://en.wikipedia.org/wiki/YAML) formatting.

**Our config is divided into 2 sections**
- `users`
- `initial_groups`


It is intuitively clear that we use `users` to configure access rights, and `initial_groups` to configure groups.


## Initial Groups
### Description of groups and subgroups
Let’s start with `initial_groups`, since that is the first thing the application reads.

Let’s look at a simple example of initializing and configuring our groups.

``` yaml
initial_groups:
  - name: notify
    ttl_policy: LazyItemTtl
```

`name` - group name

`ttl_policy` -How a group manages its items (without affecting subgroups)

We created a `notify` group with a TTL policy that relies on the TTLs of the (key, value) items added to it.

---

But let's say we want our notifications to have a cache for Android and iOS.
``` yaml
initial_groups:
    - name: notify
    ttl_policy: LazyItemTtl
    groups:
    - name: android
        ttl_policy: LazyItemTtl
    - name: iso
        ttl_policy: LazyItemTtl
```

`groups` - accepts the exact same entities as those at the higher level.

We have now structurally separated our cache.

```
/notify/android
/nofity/iso
```
---

You can create deep nestings.
``` yaml
initial_groups:
    - name: notify
    ttl_policy: LazyItemTtl
    groups:
    - name: android
        ttl_policy: LazyItemTtl
        - groups
            - name: xiaomi
            ttl_policy: LazyItemTtl

    - name: iso
        ttl_policy: LazyItemTtl
```
```
/notify/android
/notify/xiaomi

/nofity/iso
```
---

### TTL policy
Now we will examine the TTL policy in more detail.

**We have two TTL policies**
- `LazyItemTtl` - The group has no effect whatsoever on TTL. Items have their own TTL, independently.

- `PeriodicScheduled` - The group removes the TTL of an item (the cleanup thread does not take such items into account) and, at specified time intervals, deletes all items contained within it.

---

I think `LazyItemTtl` is straightforward enough, and `PeriodicScheduled` is also simple, but we should take a look at one example to be sure.

Let’s take our previous group configuration.
``` yaml
initial_groups:
    - name: notify
    ttl_policy: LazyItemTtl
    groups:
    - name: android
        ttl_policy: LazyItemTtl
        - groups
            - name: xiaomi
            ttl_policy: LazyItemTtl

    - name: iso
        ttl_policy: LazyItemTtl
```
Let's say we want our group `/notify/android/xiaomi` to be cleared every 15 seconds.

``` yaml
initial_groups:
    - name: notify
    ttl_policy: LazyItemTtl
    groups:
    - name: android
        ttl_policy: LazyItemTtl
        - groups
            - name: xiaomi
            ttl_policy:
                PeriodicScheduled:
                    time:
                        Seconds: 15

    - name: iso
        ttl_policy: LazyItemTtl
```

`Seconds` and `Minutes` available

## Users and access rights
The application strictly enforces access permissions—with no permissions granted by default—but during the development phase, it will always indicate which permission is missing.

But now let's add a `users` field.
``` yaml
users:

initial_groups:
    - name: notify
    ttl_policy: LazyItemTtl
    groups:
    - name: android
        ttl_policy: LazyItemTtl
        - groups
            - name: xiaomi
            ttl_policy: LazyItemTtl

    - name: iso
        ttl_policy: LazyItemTtl
```

This configuration will cause an error because an application without users is meaningless.

Let's add the notify-service user

``` yaml
users:
  - username: service-notify
    password: "1111"
```
- `username` - username it is used for display in logo
- `password` - The password is used only during login.

I’ve hidden `initial_groups:` to avoid cluttering things up, but it will reappear without warning whenever it’s needed.

For now, the application will throw an **error**, as it has no use for users who lack the necessary permissions.

``` yaml
users:
  - username: service-notify
    password: "1111"
    permissions:
      allowed_groups:
```
In this instance, we managed to bypass the system—not because it took pity on you, but simply because it was expecting a list of groups.

Let’s finally add permissions for the `notify` group to our user.

``` yaml
users:
  - username: service-notify
    password: "1111"
    permissions:
      allowed_groups:
        - group: notify
          permissions_groups:
            - GetItem
            - CreateItem
            - DeleteItem

initial_groups:
    - name: notify
    ttl_policy: LazyItemTtl
    groups:
    - name: android
        ttl_policy: LazyItemTtl
        - groups
            - name: xiaomi
            ttl_policy: LazyItemTtl

    - name: iso
        ttl_policy: LazyItemTtl
```
**The rights apply to all subgroups**

Our `service-notify` user has permission to retrieve, create, and delete items.

Let’s add a service that manages partners and has the authority only to add items to the partners folder—in our example, the `xiaomi` group.

``` yaml
users:
  - username: service-notify
    password: "1111"
    permissions:
      allowed_groups:
        - group: notify
          permissions_groups:
            - GetItem
            - CreateItem
            - DeleteItem

  - username: service-partners
    password: "1111"
    permissions:
      allowed_groups:
        - group: notify/xiaomi
          permissions_groups:
            - CreateItem
      allowed_groups:
        - group: notify/samsung
          permissions_groups:
            - CreateItem

initial_groups:
    - name: notify
    ttl_policy: LazyItemTtl
    groups:
    - name: android
    
        ttl_policy: LazyItemTtl
        - groups
            - name: xiaomi
            ttl_policy: LazyItemTtl

        - groups
            - name: samsung
            ttl_policy: LazyItemTtl
```

Our configuration concludes with `port`, which specifies the port on which the TCP server should start.
``` yaml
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
            - DeleteItem

  - username: service-partners
    password: "1111"
    permissions:
      allowed_groups:
        - group: notify/xiaomi
          permissions_groups:
            - CreateItem
      allowed_groups:
        - group: notify/samsung
          permissions_groups:
            - CreateItem

initial_groups:
    - name: notify
    ttl_policy: LazyItemTtl
    groups:
    - name: android
    
        ttl_policy: LazyItemTtl
        - groups
            - name: xiaomi
            ttl_policy: LazyItemTtl

        - groups
            - name: samsung
            ttl_policy: LazyItemTtl
```

Here we conclude the configuration of our application; you may return to the setup section if you wish.