# Design decisions

### src/main.rs
As I have understood, this should conceptually only do three things:
- **Define CLI interface**
- **Parse command-line arguments**
- **Dispatch to per command modules**

****
## Subfolders
### Commands
This folder should implement commands as 
 - init
 - commit
 - log
 - ...

## Core
This folder should have info about repo, commit representations and so on

