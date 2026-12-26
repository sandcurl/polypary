# Architecture (WIP)

This is the work in progress app architecture. It'll probably change a lot.

## Frontend

```mermaid
flowchart LR
    App["<b>App</b><br/>all the state"] -->|read by| Panels["<b>Panels</b><br/>files, tabs, graph"]
    Panels -->|draw| Screen["<b>Screen</b>"]
    Screen -->|click or key| Method["<b>Method on App</b><br/>open, follow_link"]
    Method -->|changes| App
```

## Backend

```mermaid
flowchart LR
    App["<b>App</b>"] -->|file to open| Loader["<b>Loader</b><br/>on its own thread"]
    Loader -->|graph| App
    File["<b>Your file</b>"] -->|read again on every save| Loader
    Loader <-->|where is this defined?| Servers["<b>Language tools</b><br/>rust-analyzer, Sorbet,<br/>TypeScript, Go"]
```
