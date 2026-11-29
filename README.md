# NestMem
NestMem is an in-memory store featuring a strict tree-like group structure and access control.

# Description
The group structure is defined in a configuration file. It is impossible to accidentally write a key to a non-existent branch or a branch outside of one's authorized scope.
Users are granted permissions for specific groups (e.g., GetItem, CreateItem, etc.), which are automatically inherited by nested subgroups.

# Docs
https://k1p1k-code.github.io/nestmem/
