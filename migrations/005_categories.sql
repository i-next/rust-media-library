CREATE TABLE categories (

    id INTEGER PRIMARY KEY AUTOINCREMENT,

    name TEXT NOT NULL UNIQUE
);

CREATE TABLE media_categories (

    media_id INTEGER NOT NULL UNIQUE,

    category_id INTEGER NOT NULL,

    FOREIGN KEY(media_id)
        REFERENCES media(id)
        ON DELETE CASCADE,

    FOREIGN KEY(category_id)
        REFERENCES categories(id)
        ON DELETE CASCADE
);