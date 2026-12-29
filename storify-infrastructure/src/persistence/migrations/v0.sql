CREATE TABLE users (
    user_id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL,
    UNIQUE (name)
);

CREATE TABLE spaces (
    space_id TEXT PRIMARY KEY NOT NULL,
    name TEXT NOT NULL
);

CREATE TABLE members (
    space_id TEXT NOT NULL,
    user_id TEXT NOT NULL,
    permission TEXT NOT NULL CHECK (permission IN ('Read', 'Write', 'Own')),
    PRIMARY KEY (space_id, user_id),
    FOREIGN KEY (space_id) REFERENCES spaces (space_id),
    FOREIGN KEY (user_id) REFERENCES users (user_id)
);

CREATE TABLE directories (
    directory_id TEXT PRIMARY KEY NOT NULL,
    owning_space_id TEXT NOT NULL,
    parent_directory_id TEXT,
    name TEXT NOT NULL,
    UNIQUE (owning_space_id, directory_id),
    FOREIGN KEY (owning_space_id) REFERENCES spaces (space_id),
    FOREIGN KEY (owning_space_id, parent_directory_id)
        REFERENCES directories (owning_space_id, directory_id)
);

CREATE TABLE stored_files (
    file_id TEXT PRIMARY KEY NOT NULL,
    directory_id TEXT NOT NULL,
    name TEXT NOT NULL,
    FOREIGN KEY (directory_id) REFERENCES directories (directory_id)
);