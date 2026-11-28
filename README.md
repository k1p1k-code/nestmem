``` bash
k1p1k-code@pc:~$ nc 127.0.0.1 2314
WAIT AUTH
auth service-notify 1111
CONNECT
in /notify create item k k 1m
OK Created
in /notify get item k value
OK Data(k)
in /notify get item k ttl
OK Data(27s)

```

Example config
``` yaml
port: 2314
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
```