# Communication

In this section, we will learn how to communicate with our TCP server.

---

Throughout all examples and analyses, we will use a consistent configuration; should it change, this will be noted.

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

        - group: notify/android
          permissions_groups:
            - CreateItem

initial_groups:
    - name: notify
    ttl_policy: LazyItemTtl
    groups:
    - name: android
        ttl_policy: LazyItemTtl
```

---

To fully grasp the protocol, I suggest interacting with the server yourself using tools like "nc".

`nc 127.0.0.1 2314`

## Authorization

Once connected, we have 5 seconds to authorize (so that the application doesn't maintain a persistent connection).

``` bash
$ nc 127.0.0.1 2314
WAIT AUTH
ERR AuthTimeout
$ 
```

**An important clarification: if you see a "$" sign at the beginning, it refers to Linux bash.**

For authorization, we use the command `auth {username} {password}`

``` bash
$ nc 127.0.0.1 2314
WAIT AUTH
auth service-message 1111
CONNECT
```

If you see the string "CONNECT," it means the connection has been established, and there is no longer any need to use `auth`.

## About parser
This is a short paragraph that will explain how a parser works from the inside.

When you first authenticate, the `process_connection` routine takes control; it establishes a single buffer that is used for all subsequent states.

For example, one of the states is authorization, during which the server sends the string "WAIT AUTH". If authorization is successful, the `handle_auth` state returns a client model (containing permissions, a username, and a password—the latter being unescaped); this model is then passed to the final state, `handle_client`, which has no timeout. **You may choose to disregard or not take in this text.**

Each state has its own parser, but here we will focus specifically on `handle_client`, as it interacts with our cache.

A string is divided into two types: `target` and `method`.

- `Target` — the specific group we are working in
- `Method` — receives a list (in any case) from the target and carries out our requirements.


## Target

There are two types of targets, `in` and `select`; each of them takes a path to the desired group.

- `in {path}` - receives as input a single path to a group
- `select {list(path)}` - receives a list of paths to groups as input

``` bash
in /notify

select /notify,/notify/android
```

## Method 
Here, we work with the path(s) obtained from the target.

So far, we have 3 methods that operate on items.

``` rust
enum TypeMethod {
    CreateItem,
    GetItem,
    DeleteItem,
}
```

Methods are directly linked to user permissions; this is precisely where you can determine exactly which group permissions you need.

Let’s take our enum and split it into lower_case_space.

``` rust
enum TypeMethod {
    create item,
    get item,
    delete item,
}
```

We will obtain all the possible methods that the parser reads. but each of them takes different arguments as input

- `{target} create item {key} {value} {ttl | none}`
- `{target} get item {key} {value | ttl}`
- `{target} delete item {key}`

## Response and errors
To automate requests (which is the only real use case), you need to understand the response and error model; if you have some familiarity with Rust, the response model is simply an `enum` that implements `Debug`.

``` rust
#[derive(Debug)]
pub enum ExecuteReply {
    Created,
    Ok,
    Data(String),
    Unkown,
}

#[derive(Debug)]
pub enum Execute{
    Reply(ExecuteReply),
    Error(ErrorExecute)
}

#[derive(Debug)]
pub enum ErrorExecute {
    ErrorType(&'static str),
    ErrorNM(ErrorNM),
    ErrorSW(ErrorSW),
    NoPermission(String),
}

#[derive(Debug)]
pub enum ErrorNM {
    NoPermissionCreateGroup,
    ObjectNotFound,
    UnhandledError,
    ParentNotExist,
    GroupExists,
    ItemExists,
    InvalidObject,
}

#[derive(Debug)]
pub enum ErrorSW {
    UpHead,
    UnknownDir,
    InvalidObject,
}
```

``` rust
#[derive(Debug)]
pub enum ErrorToken<'a> {
    Empty,
    EmptyArgs(&'a str),
    InvalidArgs(&'a str),
    UnkownToken(&'a str),
}
```

ErrorToken: it looks like you made a mistake in typing the command.
ErrorExecute is an execution error; it occurs when a change might have taken place, which is why it is wrapped in an Execute structure—much like ExecuteReply.

The output we get is `Vec<Execute>(list(Execute))`

In this way, we can handle all possible successful executions as well as executions that ended in an error.

A single method does not necessarily have just one execution; since we receive one or more paths as input, the number of executions corresponds to the number of paths.

For sorting, it is sufficient simply to align the order of the paths with the order of the returned list.

For sorting, it is sufficient simply to align the order of the paths with the order of the returned list.

``` bash
$ nc 127.0.0.1 2314
WAIT AUTH
auth service-notify 1111
CONNECT
select /notify,/notify/android create item v k 10m
OK [Reply(Created), Reply(Created)]
select /notify,/notify/android get item v value       
OK [Reply(Data("k")), Error(NoPermission("in Some(\"android\") | GetItem"))]
in /notify get item v value
OK [Reply(Data("k"))]
```