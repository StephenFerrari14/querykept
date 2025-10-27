# QueryKept

Tool to query databases with persistent connections between browser sessions. A user can connect to a database, execute queries, and come back later with the same database connection to execute more queries.

# Design
```mermaid
flowchart
    User --> UI
    UI --> HTMX
    UI --> Bulma
    UI --> API
    API --> Axum
    Axum --> SQLX
    SQLX --> Migrations["DB Migrations"]
    SQLX --> SQLite
    Axum --> Templates["HTML Templates"]
    Axum --> Manager["Database Connection Manager"]
    Manager --> Channels
    Channels --> Workers
    Workers --> Database
```

# Description
This application is a web app backed by an api using the Rust Axum framework. The web app is styled with Bulma and uses HTMX for interactivity.

My first project using HTMX and would recommend.

The backend has CRUD endpoints to manage connections to query. To handle persistent database connections the backend create a continuously running worker thread per connection per user that opens a database connection to the given database. A connection manager manages the running threads and communicates queries and result sets from the api to the worker thread via Rust channels.

![image](./docs/images/ui-screenshot.png)

# Why?
Why would you want to query with persistent database connections?

Many analytics workflows include creating temp tables for data exploration and debugging. With a persistent database connection these temp tables are kept alive and a user can do their work, close the web app for lunch, and come back right where they left off.
