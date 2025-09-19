-- 0. 打开外键约束（每个连接都要执行一次，驱动里同理）
PRAGMA foreign_keys = OFF;

drop table user;
-- 1. 用户表
CREATE TABLE IF NOT EXISTS user (
                                    id          VARCHAR PRIMARY KEY ,
                                    name    TEXT    NOT NULL UNIQUE,
                                    password TEXT NOT NULL,
                                    create_date  INTEGER NOT NULL DEFAULT (strftime('%s','now'))
    );

-- -- 2. 分类表
-- CREATE TABLE IF NOT EXISTS category (
--                                         id          INTEGER PRIMARY KEY AUTOINCREMENT,
--                                         name        TEXT NOT NULL UNIQUE,
--                                         description TEXT
-- );
--
-- -- 3. 文章表
-- CREATE TABLE IF NOT EXISTS post (
--                                     id          INTEGER PRIMARY KEY AUTOINCREMENT,
--                                     title       TEXT    NOT NULL,
--                                     body        TEXT    NOT NULL,
--                                     author_id   INTEGER NOT NULL,
--                                     category_id INTEGER,
--                                     is_published INTEGER NOT NULL DEFAULT 0 CHECK (is_published IN (0,1)),
--     created_at  INTEGER NOT NULL DEFAULT (strftime('%s','now')),
--     updated_at  INTEGER NOT NULL DEFAULT (strftime('%s','now')),
--     FOREIGN KEY (author_id)   REFERENCES user(id)    ON DELETE CASCADE,
--     FOREIGN KEY (category_id) REFERENCES category(id) ON DELETE SET NULL
--     );
--
-- -- 4. 标签多对多
-- CREATE TABLE IF NOT EXISTS tag (
--                                    id   INTEGER PRIMARY KEY AUTOINCREMENT,
--                                    name TEXT NOT NULL UNIQUE
-- );
--
-- CREATE TABLE IF NOT EXISTS post_tag (
--                                         post_id INTEGER NOT NULL,
--                                         tag_id  INTEGER NOT NULL,
--                                         PRIMARY KEY (post_id, tag_id),
--     FOREIGN KEY (post_id) REFERENCES post(id) ON DELETE CASCADE,
--     FOREIGN KEY (tag_id)  REFERENCES tag(id)  ON DELETE CASCADE
--     );
--
-- -- 5. 评论表
-- CREATE TABLE IF NOT EXISTS comment (
--                                        id          INTEGER PRIMARY KEY AUTOINCREMENT,
--                                        post_id     INTEGER NOT NULL,
--                                        user_id     INTEGER NOT NULL,
--                                        content     TEXT    NOT NULL,
--                                        created_at  INTEGER NOT NULL DEFAULT (strftime('%s','now')),
--     FOREIGN KEY (post_id) REFERENCES post(id) ON DELETE CASCADE,
--     FOREIGN KEY (user_id) REFERENCES user(id) ON DELETE CASCADE
--     );

-- 6. 常用索引
-- CREATE INDEX IF NOT EXISTS idx_post_author     ON post(author_id);
-- CREATE INDEX IF NOT EXISTS idx_post_category   ON post(category_id);
-- CREATE INDEX IF NOT EXISTS idx_comment_post    ON comment(post_id);
-- CREATE INDEX IF NOT EXISTS idx_comment_user    ON comment(user_id);

-- -- 7. 自动更新 updated_at 触发器
-- CREATE TRIGGER IF NOT EXISTS trg_post_updated
-- AFTER UPDATE ON post
--                             FOR EACH ROW
--                             WHEN NEW.updated_at = OLD.updated_at
-- BEGIN
-- UPDATE post SET updated_at = strftime('%s','now') WHERE id = NEW.id;
-- END;
--
-- -- 8. 视图：已发布文章简单列表
-- CREATE VIEW IF NOT EXISTS v_published_post AS
-- SELECT p.id,
--        p.title,
--        u.username  AS author,
--        c.name      AS category,
--        p.created_at
-- FROM post p
--          JOIN user u ON u.id = p.author_id
--          LEFT JOIN category c ON c.id = p.category_id
-- WHERE p.is_published = 1;