CREATE TABLE users (
    id TEXT PRIMARY KEY,
    username TEXT NOT NULL,
    created_at TEXT NOT NULL
);

CREATE TABLE connections (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    type TEXT NOT NULL,
    url TEXT NOT NULL,
    port INTEGER NOT NULL,
    username TEXT NOT NULL,
    password TEXT NOT NULL,
    connected BOOLEAN NOT NULL DEFAULT 0,
    worker_id TEXT
);

CREATE TABLE connection_instances (
    id TEXT PRIMARY KEY,
    connection_id TEXT NOT NULL,
    user_id TEXT NOT NULL,
    created_at TEXT NOT NULL,
    active BOOLEAN NOT NULL DEFAULT 1,
    FOREIGN KEY (connection_id) REFERENCES connections(id),
    FOREIGN KEY (user_id) REFERENCES users(id)
);

CREATE TABLE connection_notes (
    id TEXT PRIMARY KEY,
    connection_instance_id TEXT NOT NULL,
    content TEXT NOT NULL,
    created_at TEXT NOT NULL,
    FOREIGN KEY (connection_instance_id) REFERENCES connection_instances(id)
);

CREATE UNIQUE INDEX IF NOT EXISTS uniq_user_connection_instance
ON connection_instances (user_id, connection_id);
