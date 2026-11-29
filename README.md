Example of protocol usage
``` bash
$ nc 127.0.0.1 2314
WAIT AUTH
auth service-message 1111
CONNECT
in /notify/android create item app1 ads 8m
OK Created
EXIT
$ nc 127.0.0.1 2314
WAIT AUTH
ERR AuthTimeout
$ nc 127.0.0.1 2314
WAIT AUTH
auth service-notify 1111
CONNECT
in /notify/android get item app1 value
OK Data(ads)
$ nc 127.0.0.1 2314
WAIT AUTH
auth service-message 1111
CONNECT
in /notify/android get item app1 value
ERR NoPermission(GetItem)
EXIT
$ nc 127.0.0.1 2314
WAIT AUTH
auth service-notify 1111
CONNECT
in /notify/android create item app2 ads 8m    
OK Created
EXIT


$ nc 127.0.0.1 2314
WAIT AUTH
auth service-message 1111
in /message create item v k none
OK Created
in /message get item v value
OK Data(k)
...10 seconds later...
ERR ErrorNM(ObjectNotFound)
in /message get item v value
ERR ErrorNM(ObjectNotFound)
```

Example config
``` yaml
port: 2314
users:
  - username: service-notify
    password: "1111"
    Permissions:
      AllowedGroups:
        - group: notify
          PermissionsGroups:
            - GetItem
            - CreateItem
      
  - username: service-message
    password: "1111"
    Permissions:
      AllowedGroups:
        - group: message        
          PermissionsGroups:    
            - GetItem
            - CreateItem
        - group: notify/android  
          PermissionsGroups:    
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


```