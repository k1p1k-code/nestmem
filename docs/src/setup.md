# Setup

A configuration file is required to launch the application.

A simple config example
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
    ttl_policy: LazyItemTtl
    groups:
    - name: android
      ttl_policy: LazyItemTtl
          
  - name: message
    ttl_policy:
      PeriodicScheduled:
        time:
          Seconds: 30


```
For now, don't worry about the config; we'll deal with that later.

Once our configuration file has been set up, the application can be launched.
``` bash
nestmem -c config.yaml
```

We call the executable and pass the -c or --config-path argument, followed by the path to our config file.

If you see `The server is running on port {port}` in the logs, then you’ve done everything correctly.

