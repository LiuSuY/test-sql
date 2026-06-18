-- ============================================================
-- PostgreSQL 分级学习实战 — 数据库初始化脚本
-- 由 docker-entrypoint-initdb.d 在容器首次启动时自动执行
-- ============================================================

-- 设置时区
SET timezone = 'Asia/Shanghai';

-- ============================================================
-- 1. 建表（L1-L3 入门级）
-- ============================================================

-- L1: 用户主表
CREATE TABLE IF NOT EXISTS users (
    id          bigint PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    email       varchar(255) NOT NULL,
    api_key     varchar(64),
    created_at  timestamp with time zone DEFAULT CURRENT_TIMESTAMP
);

-- L1: 用户扩展表
CREATE TABLE IF NOT EXISTS users_info (
    id           bigint PRIMARY KEY REFERENCES users(id),
    nickname     varchar(64),
    gender       smallint DEFAULT 0,
    phone        varchar(20),
    points       int DEFAULT 0,
    is_deleted   smallint DEFAULT 0,
    create_time  timestamp with time zone DEFAULT CURRENT_TIMESTAMP,
    update_time  timestamp with time zone DEFAULT CURRENT_TIMESTAMP
);

-- L2: 订单表
CREATE TABLE IF NOT EXISTS orders (
    id            bigint PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    user_id       bigint NOT NULL,
    order_no      varchar(32) UNIQUE NOT NULL,
    total_amount  numeric(10,2) NOT NULL DEFAULT 0,
    order_status  smallint NOT NULL DEFAULT 1,
    create_time   timestamp with time zone DEFAULT CURRENT_TIMESTAMP,
    update_time   timestamp with time zone DEFAULT CURRENT_TIMESTAMP,
    is_deleted    smallint DEFAULT 0
);

-- L3: 商品表
CREATE TABLE IF NOT EXISTS products (
    id           bigint PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    product_name varchar(100) NOT NULL,
    category_id  bigint,
    price        numeric(10,2) NOT NULL,
    stock        int NOT NULL DEFAULT 0,
    create_time  timestamp with time zone DEFAULT CURRENT_TIMESTAMP,
    is_deleted   smallint DEFAULT 0
);

-- L3: 订单明细表
CREATE TABLE IF NOT EXISTS order_items (
    id          bigint PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    order_id    bigint NOT NULL REFERENCES orders(id),
    product_id  bigint NOT NULL REFERENCES products(id),
    quantity    int NOT NULL DEFAULT 1,
    unit_price  numeric(10,2) NOT NULL,
    subtotal    numeric(10,2) NOT NULL
);

-- ============================================================
-- 2. 索引
-- ============================================================

CREATE INDEX IF NOT EXISTS idx_orders_user_id    ON orders(user_id);
CREATE INDEX IF NOT EXISTS idx_orders_status     ON orders(order_status);
CREATE INDEX IF NOT EXISTS idx_order_items_order  ON order_items(order_id);
CREATE INDEX IF NOT EXISTS idx_order_items_product ON order_items(product_id);

-- ============================================================
-- 3. 种子数据
-- ============================================================

-- 3.1 用户（8 条）
INSERT INTO users (email, api_key) VALUES
    ('alice@example.com', 'key_alice_001'),
    ('bob@example.com',   'key_bob_002'),
    ('loco@example.com',  'key_loco_003'),
    ('dave@example.com',  'key_dave_004'),
    ('eve@example.com',   'key_eve_005'),
    ('frank@example.com', 'key_frank_006'),
    ('grace@example.com', 'key_grace_007'),
    ('heidi@example.com', 'key_heidi_008')
ON CONFLICT DO NOTHING;

-- 3.2 用户扩展（8 条）
INSERT INTO users_info (id, nickname, gender, phone, points, is_deleted) VALUES
    (1, '爱丽丝',   2, '13800000001', 120, 0),
    (2, '鲍勃',     1, '13800000002',  85, 0),
    (3, 'Loco用户', 1, '13800000003', 200, 0),
    (4, '戴夫',     1, '13800000004',  30, 0),
    (5, '伊芙',     2, '13800000005', 150, 0),
    (6, '弗兰克',   1, '13800000006',   0, 1),
    (7, '格蕾丝',   2, '13800000007',  75, 0),
    (8, '海蒂',     2, '13800000008',  60, 1)
ON CONFLICT DO NOTHING;

-- 3.3 订单（11 条）
INSERT INTO orders (user_id, order_no, total_amount, order_status, create_time) VALUES
    (1, 'ORD20260601001',  299.00, 4, '2026-06-01 10:00:00+08'),
    (1, 'ORD20260602001', 1599.00, 3, '2026-06-02 14:30:00+08'),
    (2, 'ORD20260603001',   89.00, 2, '2026-06-03 09:15:00+08'),
    (2, 'ORD20260604001',  459.00, 4, '2026-06-04 16:20:00+08'),
    (2, 'ORD20260605001',  129.00, 1, '2026-06-05 11:45:00+08'),
    (3, 'ORD20260606001',  899.00, 4, '2026-06-06 08:00:00+08'),
    (3, 'ORD20260607001',  599.00, 2, '2026-06-07 13:30:00+08'),
    (3, 'ORD20260608001',  199.00, 5, '2026-06-08 17:00:00+08'),
    (5, 'ORD20260609001',  349.00, 4, '2026-06-09 10:30:00+08'),
    (5, 'ORD20260610001',  799.00, 3, '2026-06-10 15:00:00+08'),
    (7, 'ORD20260611001',   59.00, 2, '2026-06-11 12:00:00+08')
ON CONFLICT DO NOTHING;

-- 3.4 商品（10 条）
INSERT INTO products (product_name, category_id, price, stock) VALUES
    ('机械键盘',     1,  299.00,  50),
    ('无线鼠标',     1,  149.00, 120),
    ('27寸显示器',   2, 1599.00,  15),
    ('降噪耳机',     1,  599.00,  30),
    ('DDR5内存条',   2,  459.00,   8),
    ('移动硬盘',     3,  399.00,  45),
    ('USB-C扩展坞',  3,  199.00,  60),
    ('笔记本支架',   4,   89.00, 100),
    ('摄像头',       3,  349.00,  25),
    ('桌面音箱',     4,  799.00,   5)
ON CONFLICT DO NOTHING;

-- 3.5 订单明细（12 条）
INSERT INTO order_items (order_id, product_id, quantity, unit_price, subtotal) VALUES
    ( 1,  1, 1,  299.00,  299.00),
    ( 2,  3, 1, 1599.00, 1599.00),
    ( 3,  8, 1,   89.00,   89.00),
    ( 4,  5, 1,  459.00,  459.00),
    ( 5,  2, 1,  129.00,  129.00),
    ( 6,  4, 1,  599.00,  599.00),
    ( 6,  7, 1,  199.00,  199.00),
    ( 7,  4, 1,  599.00,  599.00),
    ( 8,  7, 1,  199.00,  199.00),
    ( 9,  9, 1,  349.00,  349.00),
    (10, 10, 1,  799.00,  799.00),
    (11,  2, 1,   59.00,   59.00)
ON CONFLICT DO NOTHING;

-- ============================================================
-- 4. 验证
-- ============================================================

DO $$
DECLARE
    cnt_users       int;
    cnt_users_info  int;
    cnt_orders      int;
    cnt_products    int;
    cnt_order_items int;
BEGIN
    SELECT count(*) INTO cnt_users       FROM users;
    SELECT count(*) INTO cnt_users_info  FROM users_info;
    SELECT count(*) INTO cnt_orders      FROM orders;
    SELECT count(*) INTO cnt_products    FROM products;
    SELECT count(*) INTO cnt_order_items FROM order_items;

    RAISE NOTICE '===== 初始化完成 =====';
    RAISE NOTICE 'users:       % 条', cnt_users;
    RAISE NOTICE 'users_info:  % 条', cnt_users_info;
    RAISE NOTICE 'orders:      % 条', cnt_orders;
    RAISE NOTICE 'products:    % 条', cnt_products;
    RAISE NOTICE 'order_items: % 条', cnt_order_items;

    IF cnt_users = 0 THEN
        RAISE WARNING '种子数据未插入，请检查 init.sql';
    END IF;
END $$;
