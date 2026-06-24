use crate::exercise::{Exercise, Level, Phase, ValidateType};

/// 获取全部 4 个阶段
pub fn all_phases() -> Vec<Phase> {
    vec![
        Phase {
            id: 1,
            name: "入门级".to_string(),
            duration: "1 个月".to_string(),
            target_role: "初级开发 / 数据运营".to_string(),
            levels: vec![level_l1(), level_l2(), level_l3()],
        },
        Phase {
            id: 2,
            name: "精通级".to_string(),
            duration: "3 个月".to_string(),
            target_role: "中级开发 / 数据分析师".to_string(),
            levels: vec![level_l4(), level_l5(), level_l6()],
        },
        Phase {
            id: 3,
            name: "Master 级".to_string(),
            duration: "6 个月".to_string(),
            target_role: "高级开发 / 数据库架构师".to_string(),
            levels: vec![level_l7(), level_l8(), level_l9()],
        },
        Phase {
            id: 4,
            name: "DBA 级".to_string(),
            duration: "12 个月".to_string(),
            target_role: "中级/高级 DBA".to_string(),
            levels: vec![level_l10(), level_l11(), level_l12()],
        },
    ]
}

/// 获取指定级别
pub fn get_level(level_id: u8) -> Option<Level> {
    all_phases()
        .into_iter()
        .flat_map(|p| p.levels)
        .find(|l| l.id == level_id)
}

/// 获取指定阶段
pub fn get_phase(phase_id: u8) -> Option<Phase> {
    all_phases().into_iter().find(|p| p.id == phase_id)
}

// ============ L1: 单表 CRUD 与基础查询 ============

fn level_l1() -> Level {
    Level {
        id: 1,
        title: "单表 CRUD 与基础查询".to_string(),
        objective: "掌握四大 DML 语法，熟练处理单表条件筛选、排序、分页、聚合统计".to_string(),
        principle: "\
SQL 四大 DML 操作
================

SELECT  → 查询数据（最常用，占 80% 日常操作）
INSERT  → 插入数据
UPDATE  → 更新数据
DELETE  → 删除数据（逻辑删除 vs 物理删除）

核心语法结构：
  SELECT 列名 FROM 表名
    WHERE 条件          -- 筛选
    ORDER BY 列 ASC/DESC -- 排序
    LIMIT n OFFSET m    -- 分页
    GROUP BY 列         -- 分组
    HAVING 条件         -- 分组后筛选

关键概念：
• WHERE 在分组前过滤行，HAVING 在分组后过滤组
• 聚合函数：COUNT / SUM / AVG / MAX / MIN
• 逻辑删除(is_deleted)比物理删除更安全，可恢复
• LIKE 模糊查询：% 任意字符，_ 单个字符".to_string(),
        design_note: "单表是 SQL 学习的基础，复用已有 users + users_info 表降低入门门槛，同时巩固表结构认知".to_string(),
        schema_sql: vec![],
        exercises: vec![
            Exercise {
                id: 1,
                question: "查询所有用户的 id、邮箱、姓名，按注册时间倒序排列".to_string(),
                hint: "使用 SELECT 指定列，JOIN 关联两表，ORDER BY created_at DESC".to_string(),
                answer_sql: "SELECT u.id, u.email, ui.nickname FROM users u JOIN users_info ui ON u.id = ui.id ORDER BY u.created_at DESC".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: Some("SELECT u.id, u.email, ui.nickname FROM users u JOIN users_info ui ON u.id = ui.id ORDER BY u.created_at DESC LIMIT 3".to_string()),
                explanation: "用户基本信息分散在 users 和 users_info 两张表中，需要通过 JOIN ... ON u.id = ui.id 关联；ORDER BY created_at DESC 按注册时间从新到旧排列，DESC 表示降序".to_string(),
            },
            Exercise {
                id: 2,
                question: "查询所有性别为男（gender=1）的用户昵称与手机号".to_string(),
                hint: "WHERE gender = 1 筛选条件".to_string(),
                answer_sql: "SELECT nickname, phone FROM users_info WHERE gender = 1".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "WHERE 用于在查询前过滤行，gender = 1 表示性别为男；只需查询 users_info 单表即可获取昵称和手机号，无需 JOIN".to_string(),
            },
            Exercise {
                id: 3,
                question: "新增一条用户扩展信息（id=9，昵称\"测试用户\"，性别2，手机号13900000000，积分0）".to_string(),
                hint: "INSERT INTO users_info (id, nickname, gender, phone, points) VALUES (...)".to_string(),
                answer_sql: "INSERT INTO users_info (id, nickname, gender, phone, points) VALUES (9, '测试用户', 2, '13900000000', 0)".to_string(),
                validate_type: ValidateType::RowCount(1),
                example_sql: None,
                explanation: "INSERT INTO 表名 (列1, 列2, ...) VALUES (值1, 值2, ...) 是标准插入语法；字符串用单引号包裹，数字直接写；id 需手动指定因为 users_info.id 是外键引用 users.id".to_string(),
            },
            Exercise {
                id: 4,
                question: "将 id=1 的用户积分增加 50，同时更新 update_time 为当前时间".to_string(),
                hint: "UPDATE ... SET points = points + 50, update_time = CURRENT_TIMESTAMP WHERE id = 1".to_string(),
                answer_sql: "UPDATE users_info SET points = points + 50, update_time = CURRENT_TIMESTAMP WHERE id = 1".to_string(),
                validate_type: ValidateType::RowCount(1),
                example_sql: None,
                explanation: "UPDATE SET 支持同时修改多列，用逗号分隔；points = points + 50 是在原值基础上累加，而非覆盖；CURRENT_TIMESTAMP 返回当前时间戳；WHERE 限定更新范围，不加 WHERE 会更新全表".to_string(),
            },
            Exercise {
                id: 5,
                question: "逻辑删除 id=9 的用户（将 is_deleted 设为 1）".to_string(),
                hint: "UPDATE users_info SET is_deleted = 1 WHERE id = 9".to_string(),
                answer_sql: "UPDATE users_info SET is_deleted = 1 WHERE id = 9".to_string(),
                validate_type: ValidateType::RowCount(1),
                example_sql: None,
                explanation: "逻辑删除不真正删除数据，而是将 is_deleted 标记为 1，查询时通过 WHERE is_deleted = 0 过滤；相比 DELETE 物理删除，逻辑删除可恢复、可审计，是业务系统的常见做法".to_string(),
            },
            Exercise {
                id: 6,
                question: "查询昵称包含 \"loco\" 的用户 id 与昵称".to_string(),
                hint: "WHERE nickname LIKE '%loco%'".to_string(),
                answer_sql: "SELECT id, nickname FROM users_info WHERE nickname LIKE '%loco%'".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "LIKE 用于模糊匹配：% 匹配任意长度字符串（含空串），_ 匹配单个字符；'%loco%' 表示昵称中任意位置包含 loco 即可；注意 LIKE 不区分大小写在 PostgreSQL 中".to_string(),
            },
            Exercise {
                id: 7,
                question: "查询积分大于 50 的用户数量".to_string(),
                hint: "SELECT COUNT(*) ... WHERE points > 50".to_string(),
                answer_sql: "SELECT COUNT(*) AS cnt FROM users_info WHERE points > 50".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "COUNT(*) 统计满足条件的行数，AS cnt 给结果列起别名使输出更易读；WHERE 先过滤再聚合，比 HAVING 效率更高；COUNT(*) 包含 NULL 行，COUNT(列) 忽略该列为 NULL 的行".to_string(),
            },
            Exercise {
                id: 8,
                question: "分页查询用户列表，第 1 页，每页 5 条，按积分从高到低排序".to_string(),
                hint: "ORDER BY points DESC LIMIT 5 OFFSET 0".to_string(),
                answer_sql: "SELECT id, nickname, points FROM users_info WHERE is_deleted = 0 ORDER BY points DESC LIMIT 5 OFFSET 0".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "分页三要素：ORDER BY 排序 → LIMIT 每页条数 → OFFSET 偏移量；第 n 页的 OFFSET = (n-1) * LIMIT；先过滤 is_deleted = 0 排除已删除用户，再排序分页".to_string(),
            },
            Exercise {
                id: 9,
                question: "统计男女用户的平均积分分别是多少".to_string(),
                hint: "GROUP BY gender，AVG(points)".to_string(),
                answer_sql: "SELECT gender, AVG(points) AS avg_points FROM users_info GROUP BY gender".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "GROUP BY 按指定列分组，每个组产生一行结果；SELECT 中只能出现分组列(gender)或聚合函数(AVG)；AVG 计算平均值，自动忽略 NULL 值".to_string(),
            },
            Exercise {
                id: 10,
                question: "联表查询所有已删除用户的邮箱与昵称".to_string(),
                hint: "JOIN users 表，WHERE is_deleted = 1".to_string(),
                answer_sql: "SELECT u.email, ui.nickname FROM users u JOIN users_info ui ON u.id = ui.id WHERE ui.is_deleted = 1".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "email 在 users 表，nickname 在 users_info 表，需要 JOIN 关联；ON u.id = ui.id 指定关联条件；WHERE ui.is_deleted = 1 在关联后过滤已删除用户；表别名 u/ui 让 SQL 更简洁".to_string(),
            },
        ],
    }
}

// ============ L2: 一对多关联与聚合统计 ============

fn level_l2() -> Level {
    Level {
        id: 2,
        title: "一对多关联与聚合统计".to_string(),
        objective: "掌握 JOIN 关联、GROUP BY 聚合、子查询，理解一对多关系模型".to_string(),
        principle: "\
JOIN 关联查询
=============

INNER JOIN  → 两表匹配的行（最常用）
LEFT JOIN   → 左表全部 + 右表匹配（右表无则为 NULL）
RIGHT JOIN  → 右表全部 + 左表匹配
FULL JOIN   → 两表全部（无匹配则为 NULL）

一对多关系：用户(1) → 订单(N)
关联键：orders.user_id = users.id

聚合统计：
• GROUP BY 分组后，SELECT 只能出现分组列或聚合函数
• HAVING 对分组结果过滤（WHERE 不能用聚合函数）
• 子查询：WHERE id IN (SELECT ...) / WHERE EXISTS(...)

关键概念：
• LEFT JOIN 找\"没有关联的记录\"（WHERE 右表.id IS NULL）
• COUNT(*) vs COUNT(列)：前者含 NULL，后者不含
• SUM/AVG 自动忽略 NULL 值".to_string(),
        design_note: "用户-订单是最经典的一对多业务关系，覆盖 80% 业务关联场景，可同时练习聚合统计、状态筛选等高频操作".to_string(),
        schema_sql: vec![],
        exercises: vec![
            Exercise {
                id: 1,
                question: "查询每个用户的所有订单号与订单金额，展示用户名、邮箱".to_string(),
                hint: "JOIN users + users_info + orders，SELECT 用户名/邮箱/订单号/金额".to_string(),
                answer_sql: "SELECT ui.nickname, u.email, o.order_no, o.total_amount FROM users u JOIN users_info ui ON u.id = ui.id JOIN orders o ON u.id = o.user_id".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "三表关联：users ↔ users_info 通过 id 关联获取昵称，users ↔ orders 通过 user_id 关联获取订单；JOIN 默认是 INNER JOIN，只返回两表都有匹配的行".to_string(),
            },
            Exercise {
                id: 2,
                question: "查询所有已支付的订单，及对应的用户手机号".to_string(),
                hint: "WHERE order_status = 2（已支付），JOIN users_info 获取手机号".to_string(),
                answer_sql: "SELECT o.order_no, o.total_amount, ui.phone FROM orders o JOIN users_info ui ON o.user_id = ui.id WHERE o.order_status = 2".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "order_status 枚举：1=待支付, 2=已支付, 3=已发货, 4=已完成, 5=已取消；WHERE 在 JOIN 之后过滤，先关联再筛选状态为已支付的订单".to_string(),
            },
            Exercise {
                id: 3,
                question: "统计每个用户的订单总金额，按金额从高到低排序".to_string(),
                hint: "GROUP BY user_id，SUM(total_amount)，ORDER BY SUM DESC".to_string(),
                answer_sql: "SELECT ui.nickname, SUM(o.total_amount) AS total FROM orders o JOIN users_info ui ON o.user_id = ui.id GROUP BY o.user_id, ui.nickname ORDER BY total DESC".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "GROUP BY 将同一用户的订单分为一组，SUM 对每组的 total_amount 求和；SELECT 中非聚合列(nickname)必须出现在 GROUP BY 中；ORDER BY total DESC 使用别名排序更简洁".to_string(),
            },
            Exercise {
                id: 4,
                question: "查询订单数量超过 2 笔的用户 id 与昵称".to_string(),
                hint: "GROUP BY + HAVING COUNT(*) > 2".to_string(),
                answer_sql: "SELECT o.user_id, ui.nickname, COUNT(*) AS order_count FROM orders o JOIN users_info ui ON o.user_id = ui.id GROUP BY o.user_id, ui.nickname HAVING COUNT(*) > 2".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "HAVING 对分组后的结果进行过滤，相当于'组级 WHERE'；WHERE 在分组前过滤行，HAVING 在分组后过滤组；COUNT(*) > 2 筛选订单数超过 2 笔的用户".to_string(),
            },
            Exercise {
                id: 5,
                question: "查询 2026 年 6 月创建的所有订单总金额".to_string(),
                hint: "WHERE create_time >= '2026-06-01' AND create_time < '2026-07-01'，SUM(total_amount)".to_string(),
                answer_sql: "SELECT SUM(total_amount) AS june_total FROM orders WHERE create_time >= '2026-06-01' AND create_time < '2026-07-01'".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "时间范围查询推荐用 >= 开始 AND < 结束（左闭右开），避免用 BETWEEN（右闭可能导致边界问题）；create_time 是 timestamptz 类型，可直接与日期字符串比较".to_string(),
            },
            Exercise {
                id: 6,
                question: "查询从未下过单的用户列表".to_string(),
                hint: "LEFT JOIN orders，WHERE order_id IS NULL，或用 NOT IN 子查询".to_string(),
                answer_sql: "SELECT u.id, ui.nickname, u.email FROM users u JOIN users_info ui ON u.id = ui.id WHERE u.id NOT IN (SELECT DISTINCT user_id FROM orders)".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "NOT IN 子查询找出不在订单表中的用户，即从未下过单；也可用 LEFT JOIN orders ... WHERE o.id IS NULL 实现；DISTINCT 去重避免子查询返回重复值".to_string(),
            },
            Exercise {
                id: 7,
                question: "统计每个订单状态的订单数量与总金额".to_string(),
                hint: "GROUP BY order_status，COUNT(*) + SUM(total_amount)".to_string(),
                example_sql: None,
                answer_sql: "SELECT order_status, COUNT(*) AS order_count, SUM(total_amount) AS status_total FROM orders GROUP BY order_status ORDER BY order_status".to_string(),
                validate_type: ValidateType::ResultSet,
                explanation: "单表聚合：GROUP BY order_status 按状态分组，COUNT(*) 统计每组行数，SUM 汇总金额；ORDER BY order_status 让结果按状态值排序，便于阅读".to_string(),
            },
            Exercise {
                id: 8,
                question: "查询金额最高的 3 笔订单，及对应的用户信息".to_string(),
                hint: "ORDER BY total_amount DESC LIMIT 3，JOIN 用户表".to_string(),
                answer_sql: "SELECT o.order_no, o.total_amount, ui.nickname, u.email FROM orders o JOIN users_info ui ON o.user_id = ui.id JOIN users u ON o.user_id = u.id ORDER BY o.total_amount DESC LIMIT 3".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "ORDER BY + LIMIT 是 Top-N 查询的标准模式：先按金额降序排列，LIMIT 3 取前 3 条；多表 JOIN 获取完整信息，关联键是 orders.user_id = users.id".to_string(),
            },
        ],
    }
}

// ============ L3: 多表关联与综合查询 ============

fn level_l3() -> Level {
    Level {
        id: 3,
        title: "多表关联与综合查询".to_string(),
        objective: "掌握三表及以上关联、多维度统计，完成入门阶段综合验收".to_string(),
        principle: "\
多表关联与中间表
===============

多对多关系：订单(N) ↔ 商品(M)
通过中间表 order_items 拆解：
  orders → order_items ← products

三表 JOIN：
  SELECT ...
  FROM orders o
  JOIN order_items oi ON o.id = oi.order_id
  JOIN products p ON oi.product_id = p.id

关键概念：
• 中间表是关系型数据库的核心设计模式
• 三表关联是业务开发高频场景
• 子查询 vs JOIN：子查询更直观，JOIN 性能更好
• EXISTS 比 IN 更高效（大数据量时）
• 分组统计 + 排序 + 分页 是报表查询的三大要素".to_string(),
        design_note: "订单-商品为多对多关系，通过中间表拆解是关系型数据库的核心设计模式；三表关联是业务开发高频场景，练完可覆盖绝大多数业务查询需求".to_string(),
        schema_sql: vec![],
        exercises: vec![
            Exercise {
                id: 1,
                question: "查询 id=1 的订单包含的所有商品名称、数量、单价".to_string(),
                hint: "JOIN order_items + products，WHERE o.id = 1".to_string(),
                answer_sql: "SELECT p.product_name, oi.quantity, oi.unit_price FROM order_items oi JOIN products p ON oi.product_id = p.id WHERE oi.order_id = 1".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "order_items 是中间表，通过 product_id 关联 products 获取商品名称；WHERE oi.order_id = 1 筛选指定订单的明细；中间表是拆解多对多关系的核心设计".to_string(),
            },
            Exercise {
                id: 2,
                question: "查询每个用户累计购买的商品总数量".to_string(),
                hint: "JOIN orders + order_items，GROUP BY user_id，SUM(quantity)".to_string(),
                answer_sql: "SELECT o.user_id, ui.nickname, SUM(oi.quantity) AS total_quantity FROM orders o JOIN order_items oi ON o.id = oi.order_id JOIN users_info ui ON o.user_id = ui.id GROUP BY o.user_id, ui.nickname".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "三表关联链：users → orders → order_items；orders 通过 user_id 关联用户，order_items 通过 order_id 关联订单；SUM(oi.quantity) 对每个用户的购买数量求和".to_string(),
            },
            Exercise {
                id: 3,
                question: "查询销量最高的 5 个商品名称与销量".to_string(),
                hint: "GROUP BY product_id，SUM(quantity) DESC，LIMIT 5".to_string(),
                answer_sql: "SELECT p.product_name, SUM(oi.quantity) AS sales_volume FROM order_items oi JOIN products p ON oi.product_id = p.id GROUP BY p.id, p.product_name ORDER BY sales_volume DESC LIMIT 5".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "GROUP BY p.id, p.product_name 按商品分组（id + 名称都要出现在 GROUP BY 中）；SUM(quantity) 计算每个商品的总销量；ORDER BY + LIMIT 取 Top 5".to_string(),
            },
            Exercise {
                id: 4,
                question: "查询购买过商品 id=1 的所有用户邮箱".to_string(),
                hint: "JOIN orders + order_items + users，WHERE product_id = 1，DISTINCT".to_string(),
                answer_sql: "SELECT DISTINCT u.email FROM users u JOIN orders o ON u.id = o.user_id JOIN order_items oi ON o.id = oi.order_id WHERE oi.product_id = 1".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "三表反向关联：users ← orders ← order_items，从 order_items 找到商品，再通过 orders 找到用户；DISTINCT 去重，因为同一用户可能多次购买同一商品".to_string(),
            },
            Exercise {
                id: 5,
                question: "从明细表汇总每个订单的实际总金额，与订单表总金额做对比校验".to_string(),
                hint: "SUM(subtotal) GROUP BY order_id，JOIN orders 对比 total_amount".to_string(),
                answer_sql: "SELECT o.id AS order_id, o.total_amount AS order_total, SUM(oi.subtotal) AS items_total, o.total_amount - SUM(oi.subtotal) AS diff FROM orders o JOIN order_items oi ON o.id = oi.order_id GROUP BY o.id, o.total_amount ORDER BY o.id".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "数据校验是实际业务中的常见需求：明细表 SUM(subtotal) 应等于订单表 total_amount；diff 列为 0 表示一致，非 0 表示数据异常；GROUP BY 包含 o.total_amount 因为它是非聚合列".to_string(),
            },
            Exercise {
                id: 6,
                question: "查询每个分类下的商品数量与平均价格".to_string(),
                hint: "GROUP BY category_id，COUNT(*) + AVG(price)".to_string(),
                answer_sql: "SELECT category_id, COUNT(*) AS product_count, ROUND(AVG(price), 2) AS avg_price FROM products WHERE is_deleted = 0 GROUP BY category_id ORDER BY category_id".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "单表聚合 + 过滤：先 WHERE is_deleted = 0 排除已删除商品，再 GROUP BY category_id 分组；ROUND(AVG(price), 2) 保留两位小数避免浮点精度问题".to_string(),
            },
            Exercise {
                id: 7,
                question: "查询已完成订单中，总消费金额最高的 10 个用户".to_string(),
                hint: "WHERE order_status = 4，GROUP BY user_id，SUM DESC，LIMIT 10".to_string(),
                answer_sql: "SELECT o.user_id, ui.nickname, SUM(o.total_amount) AS total_spent FROM orders o JOIN users_info ui ON o.user_id = ui.id WHERE o.order_status = 4 GROUP BY o.user_id, ui.nickname ORDER BY total_spent DESC LIMIT 10".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "WHERE order_status = 4 先筛选已完成订单，再 GROUP BY 聚合；order_status 枚举：4=已完成，只统计已完成的消费更准确；LIMIT 10 取消费最高的前 10 名".to_string(),
            },
            Exercise {
                id: 8,
                question: "查询库存小于 10 的商品列表".to_string(),
                hint: "WHERE stock < 10 AND is_deleted = 0".to_string(),
                answer_sql: "SELECT id, product_name, price, stock FROM products WHERE stock < 10 AND is_deleted = 0 ORDER BY stock ASC".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "多条件筛选：stock < 10 找低库存商品，is_deleted = 0 排除已下架商品；ORDER BY stock ASC 按库存从低到高排列，最紧急补货的排在前面".to_string(),
            },
            Exercise {
                id: 9,
                question: "按日期分组，统计每天的订单数与销售额".to_string(),
                hint: "DATE(create_time)，COUNT(*) + SUM(total_amount)，GROUP BY 日期".to_string(),
                answer_sql: "SELECT DATE(create_time) AS order_date, COUNT(*) AS order_count, SUM(total_amount) AS daily_sales FROM orders GROUP BY DATE(create_time) ORDER BY order_date".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "DATE() 函数将 timestamptz 截断为日期，去掉时分秒；GROUP BY DATE(create_time) 按天分组；这是时间序列报表的标准写法，常用于监控每日业务趋势".to_string(),
            },
            Exercise {
                id: 10,
                question: "输出用户消费报表：包含用户 id、昵称、订单总数、消费总金额、购买商品种类数".to_string(),
                hint: "多表 JOIN + GROUP BY，COUNT(DISTINCT product_id) 计算种类数".to_string(),
                answer_sql: "SELECT o.user_id, ui.nickname, COUNT(DISTINCT o.id) AS order_count, SUM(o.total_amount) AS total_spent, COUNT(DISTINCT oi.product_id) AS product_types FROM orders o JOIN users_info ui ON o.user_id = ui.id JOIN order_items oi ON o.id = oi.order_id GROUP BY o.user_id, ui.nickname ORDER BY total_spent DESC".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "综合报表查询：COUNT(DISTINCT o.id) 统计不同订单数（避免明细行重复计数），SUM(o.total_amount) 汇总消费，COUNT(DISTINCT oi.product_id) 统计购买的不同商品种类；DISTINCT 是关键，否则 JOIN 后行数膨胀导致计数偏大".to_string(),
            },
        ],
    }
}

// ============ L4: 窗口函数与高级聚合 ============

fn level_l4() -> Level {
    Level {
        id: 4,
        title: "窗口函数与高级聚合".to_string(),
        objective: "掌握窗口函数 OVER/PARTITION BY/ROW_NUMBER/RANK/LAG/LEAD，理解窗口函数与 GROUP BY 的区别".to_string(),
        principle: "\
窗口函数（Window Functions）
========================

窗口函数对一组行（窗口）进行计算，但不像 GROUP BY 那样折叠行。
每行都能保留，同时获得聚合/排序/偏移信息。

语法结构：
  函数名() OVER (
    PARTITION BY 列   -- 分组（类似 GROUP BY 但不折叠）
    ORDER BY 列       -- 窗口内排序
    ROWS/RANGE ...    -- 窗口范围
  )

常用窗口函数：
• ROW_NUMBER() → 连续编号 1,2,3,4
• RANK()       → 并列跳号 1,1,3,4
• DENSE_RANK() → 并列不跳 1,1,2,3
• LAG(列, n)   → 当前行往前第 n 行的值
• LEAD(列, n)  → 当前行往后第 n 行的值
• SUM/AVG/COUNT OVER → 累计/分组聚合

关键概念：
• 窗口函数只能出现在 SELECT 和 ORDER BY 中
• WHERE 在窗口函数之前执行，不能用 WHERE 过滤窗口结果
• 过滤窗口结果需要用 CTE/子查询包裹".to_string(),
        design_note: "窗口函数是 SQL 中高级查询的核心能力，面试高频考点；复用已有 orders 表，无需新建表".to_string(),
        schema_sql: vec![],
        exercises: vec![
            Exercise {
                id: 1,
                question: "为每个用户的订单按时间排序编号，显示用户 id、订单号、金额、行号".to_string(),
                hint: "ROW_NUMBER() OVER (PARTITION BY user_id ORDER BY create_time)".to_string(),
                answer_sql: "SELECT user_id, order_no, total_amount, ROW_NUMBER() OVER (PARTITION BY user_id ORDER BY create_time) AS row_num FROM orders WHERE is_deleted = 0".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "ROW_NUMBER() 在每个 PARTITION BY 分组内从 1 开始编号；PARTITION BY user_id 按用户分组，ORDER BY create_time 按时间排序；窗口函数不会折叠行，每行都保留".to_string(),
            },
            Exercise {
                id: 2,
                question: "查询每个用户金额最高的订单（用 ROW_NUMBER 取每组第一条）".to_string(),
                hint: "CTE + ROW_NUMBER，WHERE rn = 1".to_string(),
                answer_sql: "WITH ranked AS (SELECT user_id, order_no, total_amount, ROW_NUMBER() OVER (PARTITION BY user_id ORDER BY total_amount DESC) AS rn FROM orders WHERE is_deleted = 0) SELECT user_id, order_no, total_amount FROM ranked WHERE rn = 1".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "窗口函数不能直接在 WHERE 中过滤，需要用 CTE 或子查询包裹；ROW_NUMBER + WHERE rn = 1 是取每组 Top 1 的经典模式；ORDER BY total_amount DESC 确保金额最高的排第一".to_string(),
            },
            Exercise {
                id: 3,
                question: "按金额对全部订单排名，显示订单号、金额、排名（并列跳号）".to_string(),
                hint: "RANK() OVER (ORDER BY total_amount DESC)".to_string(),
                answer_sql: "SELECT order_no, total_amount, RANK() OVER (ORDER BY total_amount DESC) AS amount_rank FROM orders WHERE is_deleted = 0".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "RANK() 并列时给相同排名，下一个排名跳过（如 1,1,3）；DENSE_RANK() 则不跳（1,1,2）；不写 PARTITION BY 则全局排名".to_string(),
            },
            Exercise {
                id: 4,
                question: "查询每个订单与该用户上一个订单的金额差".to_string(),
                hint: "LAG(total_amount) OVER (PARTITION BY user_id ORDER BY create_time)".to_string(),
                answer_sql: "SELECT user_id, order_no, total_amount, LAG(total_amount) OVER (PARTITION BY user_id ORDER BY create_time) AS prev_amount, total_amount - LAG(total_amount) OVER (PARTITION BY user_id ORDER BY create_time) AS amount_diff FROM orders WHERE is_deleted = 0".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "LAG(列) 获取当前行前一行的值，第一行没有前一行则返回 NULL；PARTITION BY user_id 确保只比较同一用户的订单；金额差 = 当前行 - 前一行，正数表示增长".to_string(),
            },
            Exercise {
                id: 5,
                question: "计算每个订单的累计金额（按用户分组，按时间累计）".to_string(),
                hint: "SUM(total_amount) OVER (PARTITION BY user_id ORDER BY create_time)".to_string(),
                answer_sql: "SELECT user_id, order_no, total_amount, SUM(total_amount) OVER (PARTITION BY user_id ORDER BY create_time) AS running_total FROM orders WHERE is_deleted = 0".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "SUM() OVER (PARTITION BY ... ORDER BY ...) 计算累计值；ORDER BY 使窗口从第一行累计到当前行；不加 ORDER BY 则是全组总和".to_string(),
            },
            Exercise {
                id: 6,
                question: "查询每个用户的订单金额占该用户总金额的百分比".to_string(),
                hint: "total_amount / SUM(total_amount) OVER (PARTITION BY user_id)".to_string(),
                answer_sql: "SELECT user_id, order_no, total_amount, ROUND(total_amount * 100.0 / SUM(total_amount) OVER (PARTITION BY user_id), 2) AS pct FROM orders WHERE is_deleted = 0".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "SUM() OVER (PARTITION BY user_id) 不加 ORDER BY，计算每行所在分组的总和；每行金额 / 分组总和 = 占比；* 100.0 转为百分比，ROUND 保留两位小数".to_string(),
            },
            Exercise {
                id: 7,
                question: "查询每个分类中价格最高的商品（用 DENSE_RANK）".to_string(),
                hint: "DENSE_RANK() OVER (PARTITION BY category_id ORDER BY price DESC)".to_string(),
                answer_sql: "WITH ranked AS (SELECT id, product_name, category_id, price, DENSE_RANK() OVER (PARTITION BY category_id ORDER BY price DESC) AS dr FROM products WHERE is_deleted = 0) SELECT id, product_name, category_id, price FROM ranked WHERE dr = 1".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "DENSE_RANK 并列不跳号（1,1,2,3），适合取并列第一的场景；PARTITION BY category_id 按分类分组；CTE 包裹后 WHERE dr = 1 过滤每个分类最贵的商品".to_string(),
            },
            Exercise {
                id: 8,
                question: "查询每个用户下一次订单的金额（LEAD）".to_string(),
                hint: "LEAD(total_amount) OVER (PARTITION BY user_id ORDER BY create_time)".to_string(),
                answer_sql: "SELECT user_id, order_no, total_amount, LEAD(total_amount) OVER (PARTITION BY user_id ORDER BY create_time) AS next_amount FROM orders WHERE is_deleted = 0".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "LEAD(列) 获取当前行后一行的值，与 LAG 方向相反；最后一行没有下一行则返回 NULL；常用于计算环比增长、趋势分析".to_string(),
            },
        ],
    }
}

// ============ L5: CTE 与递归查询 ============

fn level_l5() -> Level {
    Level {
        id: 5,
        title: "CTE 与递归查询".to_string(),
        objective: "掌握 WITH (CTE) 语法、递归 CTE 处理层级/树形数据，理解 CTE 与子查询的优劣".to_string(),
        principle: "\
CTE（Common Table Expression）
=============================

CTE 是命名的临时结果集，只在当前查询中有效。

语法：
  WITH cte_name AS (
    SELECT ...
  )
  SELECT ... FROM cte_name

递归 CTE：
  WITH RECURSIVE cte_name AS (
    基础查询（锚点）        -- 非递归部分，起点
    UNION ALL
    递归查询                -- 引用 cte_name 自身
  )
  SELECT ... FROM cte_name

关键概念：
• CTE 可读性优于子查询，支持多次引用
• 递归 CTE 必须有终止条件（WHERE 为空时自动停止）
• UNION ALL 合并锚点和递归结果
• 递归深度默认限制，可设置 max_recursion
• CTE 是逻辑优化，不保证物化".to_string(),
        design_note: "CTE 是复杂查询的基石，递归 CTE 处理树形/层级数据无可替代；复用 products 表的 category_id 模拟分类层级".to_string(),
        schema_sql: vec![],
        exercises: vec![
            Exercise {
                id: 1,
                question: "用 CTE 查询消费总金额超过 500 的用户昵称和总金额".to_string(),
                hint: "WITH user_spending AS (...) SELECT ... WHERE total > 500".to_string(),
                answer_sql: "WITH user_spending AS (SELECT o.user_id, SUM(o.total_amount) AS total FROM orders o WHERE o.is_deleted = 0 GROUP BY o.user_id) SELECT ui.nickname, us.total FROM user_spending us JOIN users_info ui ON us.user_id = ui.id WHERE us.total > 500".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "CTE 将聚合逻辑与过滤逻辑分离，可读性更好；WITH ... AS 定义临时结果集，后续 SELECT 直接引用；WHERE 过滤在 CTE 外部，避免 HAVING 的局限".to_string(),
            },
            Exercise {
                id: 2,
                question: "用多个 CTE 查询：每个用户的订单数、消费总额，只显示两项都大于 0 的用户".to_string(),
                hint: "WITH order_cnt AS (...), spending AS (...) JOIN".to_string(),
                answer_sql: "WITH order_cnt AS (SELECT user_id, COUNT(*) AS cnt FROM orders WHERE is_deleted = 0 GROUP BY user_id), spending AS (SELECT user_id, SUM(total_amount) AS total FROM orders WHERE is_deleted = 0 GROUP BY user_id) SELECT ui.nickname, oc.cnt AS order_count, sp.total AS total_spent FROM order_cnt oc JOIN spending sp ON oc.user_id = sp.user_id JOIN users_info ui ON oc.user_id = ui.id WHERE oc.cnt > 0 AND sp.total > 0".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "多个 CTE 用逗号分隔，每个 CTE 可引用前面定义的 CTE；将不同维度的聚合拆分为独立 CTE，逻辑更清晰；最后 JOIN 合并结果".to_string(),
            },
            Exercise {
                id: 3,
                question: "用 CTE 找出消费金额排名前 3 的用户，显示排名、昵称、金额".to_string(),
                hint: "WITH spending AS (...) SELECT ... ROW_NUMBER()".to_string(),
                answer_sql: "WITH spending AS (SELECT o.user_id, SUM(o.total_amount) AS total FROM orders o WHERE o.is_deleted = 0 GROUP BY o.user_id) SELECT ROW_NUMBER() OVER (ORDER BY s.total DESC) AS rank, ui.nickname, s.total FROM spending s JOIN users_info ui ON s.user_id = ui.id ORDER BY s.total DESC LIMIT 3".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "CTE + 窗口函数组合：CTE 先聚合，外层再用 ROW_NUMBER 排名；这种模式在报表查询中非常常见".to_string(),
            },
            Exercise {
                id: 4,
                question: "用 CTE 查询每个订单金额与平均订单金额的差值".to_string(),
                hint: "WITH avg_order AS (SELECT AVG(total_amount) AS avg_amt FROM orders)".to_string(),
                answer_sql: "WITH avg_order AS (SELECT AVG(total_amount) AS avg_amt FROM orders WHERE is_deleted = 0) SELECT o.order_no, o.total_amount, a.avg_amt, ROUND(o.total_amount - a.avg_amt, 2) AS diff FROM orders o CROSS JOIN avg_order a WHERE o.is_deleted = 0 ORDER BY o.total_amount DESC".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "CROSS JOIN 将 CTE 的单行结果（平均值）与每行订单组合；CTE 计算一次平均值，避免子查询重复计算；diff 为正表示高于平均，为负表示低于平均".to_string(),
            },
            Exercise {
                id: 5,
                question: "用 CTE 查询每个用户的首笔和末笔订单金额".to_string(),
                hint: "WITH first_order AS (...), last_order AS (...) JOIN".to_string(),
                answer_sql: "WITH first_order AS (SELECT DISTINCT ON (user_id) user_id, total_amount AS first_amount FROM orders WHERE is_deleted = 0 ORDER BY user_id, create_time), last_order AS (SELECT DISTINCT ON (user_id) user_id, total_amount AS last_amount FROM orders WHERE is_deleted = 0 ORDER BY user_id, create_time DESC) SELECT ui.nickname, fo.first_amount, lo.last_amount FROM first_order fo JOIN last_order lo ON fo.user_id = lo.user_id JOIN users_info ui ON fo.user_id = ui.id".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "DISTINCT ON 是 PostgreSQL 特有语法，取每组的第一行；ORDER BY create_time 取最早，DESC 取最晚；两个 CTE 分别找首末订单，JOIN 合并".to_string(),
            },
            Exercise {
                id: 6,
                question: "用 CTE 统计各状态订单数，并计算各状态占比".to_string(),
                hint: "WITH status_cnt AS (...), total_cnt AS (...)".to_string(),
                answer_sql: "WITH status_cnt AS (SELECT order_status, COUNT(*) AS cnt FROM orders WHERE is_deleted = 0 GROUP BY order_status), total_cnt AS (SELECT SUM(cnt) AS total FROM status_cnt) SELECT sc.order_status, sc.cnt, ROUND(sc.cnt * 100.0 / tc.total, 2) AS pct FROM status_cnt sc CROSS JOIN total_cnt tc ORDER BY sc.cnt DESC".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "两个 CTE：一个按状态分组计数，一个计算总数；CROSS JOIN 合并后计算占比；这种分层 CTE 让每步逻辑清晰".to_string(),
            },
            Exercise {
                id: 7,
                question: "用 CTE 找出连续两天都有下单的用户".to_string(),
                hint: "WITH daily AS (SELECT DISTINCT user_id, DATE(create_time) AS dt FROM orders)，LAG 偏移一天比较".to_string(),
                answer_sql: "WITH daily AS (SELECT DISTINCT user_id, DATE(create_time) AS dt FROM orders WHERE is_deleted = 0), with_prev AS (SELECT user_id, dt, LAG(dt) OVER (PARTITION BY user_id ORDER BY dt) AS prev_dt FROM daily) SELECT DISTINCT user_id FROM with_prev WHERE dt - prev_dt = 1".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "连续问题经典解法：先 DISTINCT 去重得到每日记录，再用 LAG 偏移比较相邻日期；dt - prev_dt = 1 表示间隔一天即连续；DISTINCT user_id 去重因为可能有多段连续".to_string(),
            },
            Exercise {
                id: 8,
                question: "用 CTE 计算用户留存率：6月1日下单用户中，6月2日仍下单的比例".to_string(),
                hint: "WITH day1 AS (6月1日用户), day2 AS (6月2日用户), COUNT交集".to_string(),
                answer_sql: "WITH day1 AS (SELECT DISTINCT user_id FROM orders WHERE DATE(create_time) = '2026-06-01' AND is_deleted = 0), day2 AS (SELECT DISTINCT user_id FROM orders WHERE DATE(create_time) = '2026-06-02' AND is_deleted = 0) SELECT (SELECT COUNT(*) FROM day1 d1 JOIN day2 d2 ON d1.user_id = d2.user_id) * 100.0 / (SELECT COUNT(*) FROM day1) AS retention_rate".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "留存率 = 次日仍活跃用户数 / 首日用户数 * 100%；两个 CTE 分别取两天的用户集合；JOIN 取交集即为留存用户；这是互联网产品最核心的指标之一".to_string(),
            },
        ],
    }
}

// ============ L6: 子查询与复杂条件 ============

fn level_l6() -> Level {
    Level {
        id: 6,
        title: "子查询与复杂条件".to_string(),
        objective: "掌握标量子查询、IN/EXISTS/ANY/ALL 子查询，理解相关子查询与非相关子查询的区别".to_string(),
        principle: "\
子查询（Subquery）
==================

子查询是嵌套在另一个查询中的 SELECT 语句。

分类：
• 标量子查询 → 返回单个值，可用在 SELECT/WHERE 中
• 列子查询   → 返回一列，配合 IN/ANY/ALL
• 表子查询   → 返回多行多列，用在 FROM 中

关键操作符：
  IN       → 等于列表中的任意一个
  NOT IN   → 不在列表中（注意 NULL 陷阱）
  EXISTS   → 子查询返回任何行即为真
  NOT EXISTS → 子查询无结果即为真
  ANY/SOME → 与子查询结果中任一比较
  ALL      → 与子查询结果全部比较

关键概念：
• EXISTS 比 IN 高效（大数据量时，EXISTS 找到即停）
• NOT IN 遇 NULL 返回空集，NOT EXISTS 无此问题
• 相关子查询：引用外层表，每行执行一次
• 非相关子查询：独立执行一次".to_string(),
        design_note: "子查询是 SQL 灵活性的核心体现，EXISTS vs IN 是面试必考；复用已有表结构".to_string(),
        schema_sql: vec![],
        exercises: vec![
            Exercise {
                id: 1,
                question: "查询消费金额高于平均订单金额的订单".to_string(),
                hint: "WHERE total_amount > (SELECT AVG(total_amount) FROM orders)".to_string(),
                answer_sql: "SELECT order_no, total_amount FROM orders WHERE total_amount > (SELECT AVG(total_amount) FROM orders WHERE is_deleted = 0) AND is_deleted = 0 ORDER BY total_amount DESC".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "标量子查询返回单个值（平均金额），可直接用在比较运算符右侧；子查询先执行得到平均值，外层逐行比较".to_string(),
            },
            Exercise {
                id: 2,
                question: "查询购买过商品 id=4 的用户昵称（用 EXISTS）".to_string(),
                hint: "WHERE EXISTS (SELECT 1 FROM orders ... WHERE product_id = 4)".to_string(),
                answer_sql: "SELECT ui.nickname FROM users_info ui WHERE EXISTS (SELECT 1 FROM orders o JOIN order_items oi ON o.id = oi.order_id WHERE o.user_id = ui.id AND oi.product_id = 4 AND o.is_deleted = 0)".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "EXISTS 是相关子查询，引用外层 ui.id；只要子查询返回任何行，EXISTS 即为 TRUE；EXISTS 找到匹配即停止扫描，比 IN 更高效".to_string(),
            },
            Exercise {
                id: 3,
                question: "查询从未下过订单的用户昵称（用 NOT EXISTS）".to_string(),
                hint: "NOT EXISTS (SELECT 1 FROM orders WHERE user_id = ui.id)".to_string(),
                answer_sql: "SELECT ui.nickname FROM users_info ui WHERE NOT EXISTS (SELECT 1 FROM orders o WHERE o.user_id = ui.id AND o.is_deleted = 0)".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "NOT EXISTS 找'不存在关联记录'的行，是反连接的经典写法；比 NOT IN 更安全（不受 NULL 影响）；相关子查询对外层每行执行一次".to_string(),
            },
            Exercise {
                id: 4,
                question: "查询金额大于任意已取消订单金额的订单".to_string(),
                hint: "WHERE total_amount > ANY (SELECT total_amount FROM orders WHERE order_status = 5)".to_string(),
                answer_sql: "SELECT order_no, total_amount FROM orders WHERE total_amount > ANY (SELECT total_amount FROM orders WHERE order_status = 5 AND is_deleted = 0) AND is_deleted = 0 ORDER BY total_amount".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "> ANY 等价于 > MIN(子查询结果)，即大于子查询中最小值即可；> ALL 等价于 > MAX(子查询结果)，必须大于所有值；ANY 和 SOME 完全等价".to_string(),
            },
            Exercise {
                id: 5,
                question: "查询每个用户金额最大的订单，用标量子查询实现".to_string(),
                hint: "WHERE total_amount = (SELECT MAX(total_amount) FROM orders WHERE user_id = o.user_id)".to_string(),
                answer_sql: "SELECT o.user_id, o.order_no, o.total_amount FROM orders o WHERE o.total_amount = (SELECT MAX(o2.total_amount) FROM orders o2 WHERE o2.user_id = o.user_id AND o2.is_deleted = 0) AND o.is_deleted = 0".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "相关子查询：子查询引用外层 o.user_id，每行执行一次；MAX 找该用户最大金额，外层等值匹配；如果有并列最大值会返回多行".to_string(),
            },
            Exercise {
                id: 6,
                question: "查询订单数最多的用户昵称和订单数（用子查询）".to_string(),
                hint: "HAVING COUNT(*) = (SELECT MAX(cnt) FROM (SELECT COUNT(*) AS cnt ...))".to_string(),
                answer_sql: "SELECT ui.nickname, COUNT(*) AS order_count FROM orders o JOIN users_info ui ON o.user_id = ui.id WHERE o.is_deleted = 0 GROUP BY o.user_id, ui.nickname HAVING COUNT(*) = (SELECT MAX(cnt) FROM (SELECT COUNT(*) AS cnt FROM orders WHERE is_deleted = 0 GROUP BY user_id) sub)".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "嵌套子查询：最内层统计每用户订单数，中间层取最大值，外层 HAVING 过滤等于最大值的用户；这种模式适合找'最'值对应的记录".to_string(),
            },
            Exercise {
                id: 7,
                question: "查询价格高于所有分类平均价的商品名称和价格".to_string(),
                hint: "WHERE price > ALL (SELECT AVG(price) FROM products GROUP BY category_id)".to_string(),
                answer_sql: "SELECT product_name, price FROM products WHERE price > ALL (SELECT AVG(price) FROM products WHERE is_deleted = 0 GROUP BY category_id) AND is_deleted = 0 ORDER BY price DESC".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "> ALL 必须大于子查询的所有值，即大于最大值；子查询返回每个分类的平均价；只有高于所有分类平均价的商品才符合条件".to_string(),
            },
            Exercise {
                id: 8,
                question: "用 IN 查询购买过分类 id=1 商品的用户 id".to_string(),
                hint: "WHERE user_id IN (SELECT user_id FROM orders JOIN order_items ... WHERE category_id = 1)".to_string(),
                answer_sql: "SELECT DISTINCT o.user_id FROM orders o WHERE o.user_id IN (SELECT o2.user_id FROM orders o2 JOIN order_items oi ON o2.id = oi.order_id JOIN products p ON oi.product_id = p.id WHERE p.category_id = 1 AND o2.is_deleted = 0) AND o.is_deleted = 0".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "IN 子查询先执行得到用户 id 列表，外层逐行判断是否在列表中；IN 适合子查询结果集较小的场景；大数据量时 EXISTS 性能更优".to_string(),
            },
        ],
    }
}

// ============ L7: 高级 JOIN 与数据透视 ============

fn level_l7() -> Level {
    Level {
        id: 7,
        title: "高级 JOIN 与数据透视".to_string(),
        objective: "掌握自连接、CROSS JOIN、UNION、行转列（crosstab），理解不同 JOIN 类型的适用场景".to_string(),
        principle: "\
高级 JOIN 与数据变换
====================

自连接（Self Join）：
  表与自身 JOIN，用不同别名区分
  适用：层级关系、同表比较

CROSS JOIN：
  笛卡尔积，M×N 行
  适用：生成组合、配对

UNION / UNION ALL：
  合并多个查询结果
  UNION 去重，UNION ALL 不去重（更快）

行转列（Pivot）：
  CASE WHEN + 聚合函数
  或 PostgreSQL 的 crosstab() 函数

关键概念：
• 自连接必须用别名区分同一表的两个实例
• UNION 要求各查询列数、类型一致
• 行转列是报表开发的核心技能".to_string(),
        design_note: "高级 JOIN 和数据透视是报表开发的核心能力；复用已有表结构，无需新建表".to_string(),
        schema_sql: vec![],
        exercises: vec![
            Exercise {
                id: 1,
                question: "用自连接查询同一用户中，后一单金额比前一单高的订单对".to_string(),
                hint: "FROM orders o1 JOIN orders o2 ON o1.user_id = o2.user_id AND o2.create_time > o1.create_time".to_string(),
                answer_sql: "SELECT o1.user_id, o1.order_no AS earlier_order, o1.total_amount AS earlier_amount, o2.order_no AS later_order, o2.total_amount AS later_amount FROM orders o1 JOIN orders o2 ON o1.user_id = o2.user_id AND o2.create_time > o1.create_time AND o2.total_amount > o1.total_amount WHERE o1.is_deleted = 0 AND o2.is_deleted = 0 ORDER BY o1.user_id, o1.create_time".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "自连接用不同别名 o1/o2 代表同一表的两个实例；o2.create_time > o1.create_time 确保后一单在后；o2.total_amount > o1.total_amount 筛选金额增长".to_string(),
            },
            Exercise {
                id: 2,
                question: "用 CROSS JOIN 生成用户和商品分类的完整组合".to_string(),
                hint: "FROM users_info CROSS JOIN (SELECT DISTINCT category_id FROM products)".to_string(),
                answer_sql: "SELECT ui.id AS user_id, ui.nickname, c.category_id FROM users_info ui CROSS JOIN (SELECT DISTINCT category_id FROM products WHERE is_deleted = 0) c WHERE ui.is_deleted = 0 ORDER BY ui.id, c.category_id".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "CROSS JOIN 生成笛卡尔积，M 个用户 × N 个分类 = M×N 行；常用于生成完整矩阵，再 LEFT JOIN 实际数据找出空缺".to_string(),
            },
            Exercise {
                id: 3,
                question: "用 UNION 合并已付款和已发货订单，显示订单号、状态、金额".to_string(),
                hint: "SELECT ... WHERE order_status = 2 UNION ALL SELECT ... WHERE order_status = 3".to_string(),
                answer_sql: "SELECT order_no, order_status, total_amount FROM orders WHERE order_status = 2 AND is_deleted = 0 UNION ALL SELECT order_no, order_status, total_amount FROM orders WHERE order_status = 3 AND is_deleted = 0 ORDER BY order_status, total_amount DESC".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "UNION ALL 合并两个查询结果，不去重（比 UNION 快）；两个查询的列数和类型必须一致；ORDER BY 作用于整个合并结果".to_string(),
            },
            Exercise {
                id: 4,
                question: "行转列：按用户显示各状态订单数量（列：用户昵称、待付款数、已付款数、已完成数）".to_string(),
                hint: "CASE WHEN order_status = x THEN 1 ELSE 0 END + SUM".to_string(),
                answer_sql: "SELECT ui.nickname, SUM(CASE WHEN o.order_status = 1 THEN 1 ELSE 0 END) AS pending_count, SUM(CASE WHEN o.order_status = 2 THEN 1 ELSE 0 END) AS paid_count, SUM(CASE WHEN o.order_status = 4 THEN 1 ELSE 0 END) AS done_count FROM users_info ui LEFT JOIN orders o ON ui.id = o.user_id AND o.is_deleted = 0 WHERE ui.is_deleted = 0 GROUP BY ui.id, ui.nickname ORDER BY ui.id".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "行转列经典模式：CASE WHEN 将行值转为列，SUM 聚合；LEFT JOIN 确保没有订单的用户也显示（计数为 0）；这是报表开发最常用的技巧".to_string(),
            },
            Exercise {
                id: 5,
                question: "行转列：按分类显示各价格区间的商品数量（<100, 100-500, >500）".to_string(),
                hint: "CASE WHEN price < 100 THEN 1 ELSE 0 END + GROUP BY category_id".to_string(),
                answer_sql: "SELECT category_id, SUM(CASE WHEN price < 100 THEN 1 ELSE 0 END) AS low_price, SUM(CASE WHEN price >= 100 AND price <= 500 THEN 1 ELSE 0 END) AS mid_price, SUM(CASE WHEN price > 500 THEN 1 ELSE 0 END) AS high_price FROM products WHERE is_deleted = 0 GROUP BY category_id ORDER BY category_id".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "价格区间用 CASE WHEN 划分，每个区间一列；SUM 计数比 COUNT 更直观（1/0 求和）；注意区间边界不要重叠".to_string(),
            },
            Exercise {
                id: 6,
                question: "用 FULL JOIN 查询所有用户和所有订单，包括没有订单的用户和没有对应用户的订单".to_string(),
                hint: "FROM users_info FULL JOIN orders ON users_info.id = orders.user_id".to_string(),
                answer_sql: "SELECT ui.nickname, o.order_no, o.total_amount FROM users_info ui FULL JOIN orders o ON ui.id = o.user_id WHERE ui.is_deleted = 0 OR ui.is_deleted IS NULL ORDER BY COALESCE(ui.id, 0), o.create_time".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "FULL JOIN 返回两表所有行，无匹配则为 NULL；COALESCE 处理 NULL 排序；WHERE 条件需考虑 NULL 情况".to_string(),
            },
            Exercise {
                id: 7,
                question: "查询每个用户的首笔订单信息（用 LEFT JOIN + 自连接实现）".to_string(),
                hint: "LEFT JOIN orders o2 ON o1.user_id = o2.user_id AND o2.create_time < o1.create_time，WHERE o2.id IS NULL".to_string(),
                answer_sql: "SELECT o1.user_id, ui.nickname, o1.order_no, o1.total_amount FROM orders o1 LEFT JOIN orders o2 ON o1.user_id = o2.user_id AND o2.create_time < o1.create_time AND o2.is_deleted = 0 JOIN users_info ui ON o1.user_id = ui.id WHERE o2.id IS NULL AND o1.is_deleted = 0 ORDER BY o1.user_id".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "LEFT JOIN + IS NULL 找最小值的经典模式：o2 找比 o1 更早的订单，找不到（IS NULL）说明 o1 是最早的；比子查询更高效".to_string(),
            },
            Exercise {
                id: 8,
                question: "用 UNION ALL 合并用户表和订单表的时间线，显示事件类型、关联 id、时间".to_string(),
                hint: "SELECT '注册' AS event, id, created_at UNION ALL SELECT '下单', user_id, create_time".to_string(),
                answer_sql: "SELECT '注册' AS event_type, id AS related_id, created_at AS event_time FROM users UNION ALL SELECT '下单' AS event_type, user_id AS related_id, create_time AS event_time FROM orders WHERE is_deleted = 0 ORDER BY event_time".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "UNION ALL 合并不同类型的事件为统一时间线；event_type 列标识来源；ORDER BY event_time 按时间排序；这是用户行为分析的常见模式".to_string(),
            },
            Exercise {
                id: 9,
                question: "行转列：按月份显示各用户的消费金额（6月各周）".to_string(),
                hint: "EXTRACT(WEEK FROM create_time)，CASE WHEN + SUM".to_string(),
                answer_sql: "SELECT ui.nickname, SUM(CASE WHEN EXTRACT(WEEK FROM o.create_time) = 22 THEN o.total_amount ELSE 0 END) AS week22, SUM(CASE WHEN EXTRACT(WEEK FROM o.create_time) = 23 THEN o.total_amount ELSE 0 END) AS week23, SUM(CASE WHEN EXTRACT(WEEK FROM o.create_time) = 24 THEN o.total_amount ELSE 0 END) AS week24 FROM users_info ui LEFT JOIN orders o ON ui.id = o.user_id AND o.is_deleted = 0 WHERE ui.is_deleted = 0 GROUP BY ui.id, ui.nickname ORDER BY ui.id".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "EXTRACT(WEEK FROM ...) 提取周数；CASE WHEN 按周分列；LEFT JOIN 确保无消费用户也显示；这是时间维度透视的标准写法".to_string(),
            },
            Exercise {
                id: 10,
                question: "用自连接找出价格差距最大的同分类商品对".to_string(),
                hint: "FROM products p1 JOIN products p2 ON p1.category_id = p2.category_id AND p1.id < p2.id".to_string(),
                answer_sql: "SELECT p1.category_id, p1.product_name AS cheaper, p1.price AS price1, p2.product_name AS expensive, p2.price AS price2, p2.price - p1.price AS price_diff FROM products p1 JOIN products p2 ON p1.category_id = p2.category_id AND p1.id < p2.id WHERE p1.is_deleted = 0 AND p2.is_deleted = 0 ORDER BY price_diff DESC LIMIT 1".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "自连接 p1.id < p2.id 避免重复配对和自配对；同分类条件 p1.category_id = p2.category_id；ORDER BY price_diff DESC LIMIT 1 取差距最大的一对".to_string(),
            },
        ],
    }
}

// ============ L8: 事务与并发控制 ============

fn level_l8() -> Level {
    Level {
        id: 8,
        title: "事务与并发控制".to_string(),
        objective: "掌握事务 ACID、BEGIN/COMMIT/ROLLBACK、隔离级别、行锁与死锁基础".to_string(),
        principle: "\
事务（Transaction）
====================

事务是一组操作的逻辑单元，要么全部成功，要么全部回滚。

ACID 特性：
  A 原子性 → 事务不可分割，全做或全不做
  C 一致性 → 事务前后数据满足约束
  I 隔离性 → 并发事务互不干扰
  D 持久性 → 提交后数据永久保存

基本语法：
  BEGIN;        -- 开始事务
  SQL 语句...    -- 执行操作
  COMMIT;       -- 提交（永久生效）
  ROLLBACK;     -- 回滚（撤销全部）

隔离级别（低→高）：
  READ UNCOMMITTED → 脏读
  READ COMMITTED   → 不可重复读（PG 默认）
  REPEATABLE READ  → 幻读
  SERIALIZABLE     → 完全隔离

关键概念：
• 单条 SQL 自动包装为事务（隐式事务）
• BEGIN 后必须 COMMIT 或 ROLLBACK
• SELECT ... FOR UPDATE 加行锁
• 死锁：两个事务互相等待对方释放锁".to_string(),
        design_note: "事务是数据库可靠性的基石，理解 ACID 和隔离级别是中高级开发必备；本级别用 SELECT 查询理解事务状态".to_string(),
        schema_sql: vec![],
        exercises: vec![
            Exercise {
                id: 1,
                question: "查询当前数据库的默认事务隔离级别".to_string(),
                hint: "SELECT current_setting('transaction_isolation')".to_string(),
                answer_sql: "SELECT current_setting('transaction_isolation') AS isolation_level".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "current_setting() 获取 PostgreSQL 配置参数；transaction_isolation 是当前隔离级别；PostgreSQL 默认为 read committed".to_string(),
            },
            Exercise {
                id: 2,
                question: "查询当前活动事务的数量".to_string(),
                hint: "SELECT count(*) FROM pg_stat_activity WHERE state = 'idle in transaction'".to_string(),
                answer_sql: "SELECT COUNT(*) AS active_tx_count FROM pg_stat_activity WHERE state = 'idle in transaction'".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "pg_stat_activity 是 PostgreSQL 内置视图，记录所有连接状态；state = 'idle in transaction' 表示事务已开始但空闲（可能忘记提交）；长事务会阻止 VACUUM 清理".to_string(),
            },
            Exercise {
                id: 3,
                question: "查询当前数据库的所有锁信息".to_string(),
                hint: "SELECT * FROM pg_locks WHERE database = (SELECT oid FROM pg_database WHERE datname = current_database())".to_string(),
                answer_sql: "SELECT locktype, relation::regclass, mode, granted FROM pg_locks WHERE database = (SELECT oid FROM pg_database WHERE datname = current_database()) ORDER BY locktype".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "pg_locks 记录当前所有锁；locktype 锁类型（relation/transactionid 等）；mode 锁模式（AccessShareLock/RowExclusiveLock 等）；granted 是否已获取；::regclass 将 OID 转为表名".to_string(),
            },
            Exercise {
                id: 4,
                question: "查询 orders 表的行锁等待情况".to_string(),
                hint: "pg_locks JOIN pg_stat_activity，relation = 'orders'::regclass".to_string(),
                answer_sql: "SELECT l.locktype, l.mode, l.granted, a.query FROM pg_locks l JOIN pg_stat_activity a ON l.pid = a.pid WHERE l.relation = 'orders'::regclass ORDER BY l.granted".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "pg_locks JOIN pg_stat_activity 可看到哪个查询在等什么锁；granted = false 表示正在等待；这是排查锁冲突的标准方法".to_string(),
            },
            Exercise {
                id: 5,
                question: "查询当前数据库连接数和最大连接数".to_string(),
                hint: "SELECT count(*) FROM pg_stat_activity, current_setting('max_connections')".to_string(),
                answer_sql: "SELECT (SELECT COUNT(*) FROM pg_stat_activity) AS current_connections, current_setting('max_connections')::int AS max_connections".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "pg_stat_activity 每行代表一个连接；current_setting('max_connections') 获取最大连接数配置；连接数接近上限时需要排查连接泄漏".to_string(),
            },
            Exercise {
                id: 6,
                question: "查询所有长事务（运行超过 60 秒的事务）".to_string(),
                hint: "pg_stat_activity WHERE state = 'idle in transaction' AND now() - query_start > interval '60 seconds'".to_string(),
                answer_sql: "SELECT pid, now() - query_start AS duration, query FROM pg_stat_activity WHERE state = 'idle in transaction' AND now() - query_start > interval '60 seconds' ORDER BY duration DESC".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "长事务是数据库性能杀手：阻止 VACUUM、占用连接、可能导致死锁；now() - query_start 计算持续时间；发现长事务应尽快处理".to_string(),
            },
            Exercise {
                id: 7,
                question: "查询 orders 表的最近死锁统计".to_string(),
                hint: "SELECT * FROM pg_stat_database WHERE datname = current_database()，deadlocks 列".to_string(),
                answer_sql: "SELECT datname, deadlocks, conflicts FROM pg_stat_database WHERE datname = current_database()".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "pg_stat_database 统计数据库级别的信息；deadlocks 是累计死锁次数；conflicts 是恢复冲突次数；这些是监控数据库健康的关键指标".to_string(),
            },
            Exercise {
                id: 8,
                question: "查询当前会话的事务 ID".to_string(),
                hint: "SELECT txid_current()".to_string(),
                answer_sql: "SELECT txid_current() AS current_txid".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "txid_current() 返回当前事务 ID；每个事务有唯一递增 ID；事务 ID 用于 MVCC 可见性判断和逻辑复制".to_string(),
            },
        ],
    }
}

// ============ L9: 索引与查询优化 ============

fn level_l9() -> Level {
    Level {
        id: 9,
        title: "索引与查询优化".to_string(),
        objective: "掌握 EXPLAIN ANALYZE、索引类型、覆盖索引、索引优化策略，理解查询计划".to_string(),
        principle: "\
索引与查询优化
==============

索引类型：
  B-Tree    → 默认，适合等值/范围/排序
  Hash      → 等值查询（少用）
  GIN       → 全文搜索、JSONB、数组
  GiST      → 地理空间、范围类型
  BRIN      → 大表有序列的块级索引

查看查询计划：
  EXPLAIN SQL          -- 只看计划不执行
  EXPLAIN ANALYZE SQL  -- 执行并显示实际耗时

关键指标：
  Seq Scan    → 全表扫描（通常需优化）
  Index Scan  → 索引扫描（快）
  Bitmap Scan → 批量索引扫描
  cost=0.00..1.00 → 预估成本
  rows=100    → 预估行数

优化原则：
• WHERE/JOIN/ORDER BY 列建索引
• 高选择性列优先（区分度高的列）
• 覆盖索引避免回表
• 避免在索引列上使用函数
• LIKE '%xxx' 无法用索引".to_string(),
        design_note: "索引优化是 DBA 和高级开发的核心技能，EXPLAIN 是诊断工具；复用已有表结构".to_string(),
        schema_sql: vec![],
        exercises: vec![
            Exercise {
                id: 1,
                question: "查看 orders 表的所有索引".to_string(),
                hint: "SELECT * FROM pg_indexes WHERE tablename = 'orders'".to_string(),
                answer_sql: "SELECT indexname, indexdef FROM pg_indexes WHERE tablename = 'orders' ORDER BY indexname".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "pg_indexes 视图列出表的所有索引；indexname 索引名，indexdef 索引定义；主键自动创建索引".to_string(),
            },
            Exercise {
                id: 2,
                question: "查看 SELECT * FROM orders WHERE user_id = 1 的查询计划".to_string(),
                hint: "EXPLAIN SELECT * FROM orders WHERE user_id = 1".to_string(),
                answer_sql: "SELECT plan FROM EXPLAIN(SELECT * FROM orders WHERE user_id = 1)".to_string(),
                validate_type: ValidateType::Contains(vec!["Index Scan".to_string(), "orders".to_string()]),
                example_sql: None,
                explanation: "EXPLAIN 显示查询计划但不执行；Index Scan 表示使用索引扫描；如果显示 Seq Scan 则说明没走索引，需要优化".to_string(),
            },
            Exercise {
                id: 3,
                question: "查询 orders 表各索引的使用统计".to_string(),
                hint: "pg_stat_user_indexes WHERE relname = 'orders'".to_string(),
                answer_sql: "SELECT indexrelname, idx_scan, idx_tup_read, idx_tup_fetch FROM pg_stat_user_indexes WHERE relname = 'orders' ORDER BY idx_scan DESC".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "pg_stat_user_indexes 统计索引使用情况；idx_scan 索引扫描次数，idx_tup_read 读取条目数；idx_scan = 0 的索引可能无用，考虑删除".to_string(),
            },
            Exercise {
                id: 4,
                question: "查询 orders 表的表级统计信息（行数、死行数、最后清理时间）".to_string(),
                hint: "pg_stat_user_tables WHERE relname = 'orders'".to_string(),
                answer_sql: "SELECT relname, n_live_tup, n_dead_tup, last_vacuum, last_autovacuum, last_analyze FROM pg_stat_user_tables WHERE relname = 'orders'".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "n_live_tup 活行数，n_dead_tup 死行数（UPDATE/DELETE 后的旧版本）；n_dead_tup 过多需要 VACUUM；last_vacuum/last_autovacuum 最后清理时间".to_string(),
            },
            Exercise {
                id: 5,
                question: "查询所有未使用过的索引（idx_scan = 0 且非主键）".to_string(),
                hint: "pg_stat_user_indexes WHERE idx_scan = 0，排除主键".to_string(),
                answer_sql: "SELECT schemaname, relname, indexrelname FROM pg_stat_user_indexes WHERE idx_scan = 0 AND indexrelname NOT LIKE '%_pkey' ORDER BY relname".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "idx_scan = 0 表示索引从未被使用；非主键索引（排除 _pkey）如果从未使用，可以考虑删除以减少写入开销；删除前需确认不是刚创建的".to_string(),
            },
            Exercise {
                id: 6,
                question: "查看 products 表的列统计信息".to_string(),
                hint: "pg_stats WHERE tablename = 'products'".to_string(),
                answer_sql: "SELECT attname, null_frac, avg_width, n_distinct FROM pg_stats WHERE tablename = 'products' ORDER BY attname".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "pg_stats 存储列的统计信息；null_frac NULL 比例，avg_width 平均宽度，n_distinct 不同值数量估算；优化器用这些信息选择执行计划".to_string(),
            },
            Exercise {
                id: 7,
                question: "查询数据库中占用空间最大的 5 个表".to_string(),
                hint: "pg_relation_size + pg_total_relation_size，ORDER BY DESC LIMIT 5".to_string(),
                answer_sql: "SELECT relname, pg_size_pretty(pg_relation_size(relid)) AS table_size, pg_size_pretty(pg_total_relation_size(relid)) AS total_size FROM pg_stat_user_tables ORDER BY pg_total_relation_size(relid) DESC LIMIT 5".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "pg_relation_size 只算数据，pg_total_relation_size 包含索引和 TOAST；pg_size_pretty 格式化为人类可读（KB/MB/GB）；大表是优化重点".to_string(),
            },
            Exercise {
                id: 8,
                question: "查看 SELECT * FROM orders WHERE order_no = 'ORD20260601001' 的查询计划".to_string(),
                hint: "EXPLAIN SELECT ... WHERE order_no = ...".to_string(),
                answer_sql: "SELECT plan FROM EXPLAIN(SELECT * FROM orders WHERE order_no = 'ORD20260601001')".to_string(),
                validate_type: ValidateType::Contains(vec!["Index Scan".to_string(), "orders".to_string()]),
                example_sql: None,
                explanation: "order_no 有 UNIQUE 索引，等值查询走 Index Scan；UNIQUE 约束自动创建唯一索引；这是最高效的查询方式之一".to_string(),
            },
            Exercise {
                id: 9,
                question: "查询 orders 表的缓存命中率".to_string(),
                hint: "pg_stat_user_tables，heap_blks_hit / (heap_blks_hit + heap_blks_read)".to_string(),
                answer_sql: "SELECT relname, CASE WHEN heap_blks_hit + heap_blks_read > 0 THEN ROUND(heap_blks_hit * 100.0 / (heap_blks_hit + heap_blks_read), 2) ELSE 0 END AS cache_hit_ratio FROM pg_stat_user_tables WHERE relname = 'orders'".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "heap_blks_hit 缓存命中次数，heap_blks_read 磁盘读取次数；命中率 > 99% 为健康；低于 95% 需要增加 shared_buffers".to_string(),
            },
            Exercise {
                id: 10,
                question: "查询所有表的索引总大小与数据大小对比".to_string(),
                hint: "pg_relation_size vs pg_indexes_size".to_string(),
                answer_sql: "SELECT relname, pg_size_pretty(pg_relation_size(relid)) AS data_size, pg_size_pretty(pg_indexes_size(relid)) AS index_size FROM pg_stat_user_tables ORDER BY pg_indexes_size(relid) DESC".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "pg_indexes_size 计算表的所有索引总大小；索引过大可能需要重建（REINDEX）；索引大小与数据大小的比例反映索引效率".to_string(),
            },
        ],
    }
}

// ============ L10: 备份恢复与数据迁移 ============

fn level_l10() -> Level {
    Level {
        id: 10,
        title: "备份恢复与数据迁移".to_string(),
        objective: "掌握 pg_dump/pg_restore、COPY 导入导出、数据迁移策略，理解逻辑备份与物理备份的区别".to_string(),
        principle: "\
备份恢复与数据迁移
==================

逻辑备份（导出 SQL）：
  pg_dump dbname > backup.sql        -- 单库
  pg_dumpall > all_backup.sql        -- 全实例
  pg_dump -Fc dbname > backup.dump   -- 自定义格式（压缩）

恢复：
  psql dbname < backup.sql           -- SQL 格式恢复
  pg_restore -d dbname backup.dump   -- 自定义格式恢复

数据导入导出：
  COPY table TO '/path/file.csv' CSV HEADER    -- 导出
  COPY table FROM '/path/file.csv' CSV HEADER  -- 导入
  \\copy table FROM '/path/file.csv' CSV HEADER -- 客户端导入

关键概念：
• 逻辑备份：导出 SQL 语句，可跨版本，但慢
• 物理备份：复制数据文件（pg_basebackup），快但版本敏感
• COPY 比 INSERT 快 10-100 倍
• \\copy 在客户端执行，不需要超级用户
• WAL 归档实现时间点恢复（PITR）".to_string(),
        design_note: "备份恢复是 DBA 第一要务，数据迁移是日常操作；本级别通过查询系统视图理解备份状态".to_string(),
        schema_sql: vec![],
        exercises: vec![
            Exercise {
                id: 1,
                question: "查询当前数据库的所有表行数估算（用于评估备份大小）".to_string(),
                hint: "pg_class reltuples 估算行数".to_string(),
                answer_sql: "SELECT relname, reltuples::bigint AS estimated_rows FROM pg_class WHERE relkind = 'r' AND relnamespace = (SELECT oid FROM pg_namespace WHERE nspname = 'public') ORDER BY reltuples DESC".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "pg_class.reltuples 是优化器估算的行数（ANALYZE 后更新）；relkind = 'r' 只看普通表；用于快速评估备份范围，比 COUNT(*) 快得多".to_string(),
            },
            Exercise {
                id: 2,
                question: "查询当前数据库的 WAL（预写日志）位置".to_string(),
                hint: "SELECT pg_current_wal_lsn()".to_string(),
                answer_sql: "SELECT pg_current_wal_lsn() AS current_wal_lsn".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "pg_current_wal_lsn() 返回当前 WAL 写入位置；WAL 是 PostgreSQL 崩溃恢复和时间点恢复（PITR）的基础；LSN（Log Sequence Number）是日志的唯一标识".to_string(),
            },
            Exercise {
                id: 3,
                question: "查询 WAL 归档状态".to_string(),
                hint: "pg_stat_archiver".to_string(),
                answer_sql: "SELECT archived_count, failed_count, last_archived_wal, last_archived_time FROM pg_stat_archiver".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "pg_stat_archiver 统计 WAL 归档情况；archived_count 成功归档次数，failed_count 失败次数；failed_count > 0 需要排查归档配置".to_string(),
            },
            Exercise {
                id: 4,
                question: "查询当前数据库的复制槽信息".to_string(),
                hint: "pg_replication_slots".to_string(),
                answer_sql: "SELECT slot_name, slot_type, active, restart_lsn FROM pg_replication_slots".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "复制槽确保 WAL 不被删除直到消费；active = false 的复制槽会导致 WAL 堆积；不用的复制槽应及时删除".to_string(),
            },
            Exercise {
                id: 5,
                question: "查询数据库中所有自定义对象（表、索引、视图、函数）的数量".to_string(),
                hint: "pg_class WHERE relnamespace = public schema，GROUP BY relkind".to_string(),
                answer_sql: "SELECT CASE relkind WHEN 'r' THEN '表' WHEN 'i' THEN '索引' WHEN 'v' THEN '视图' WHEN 'm' THEN '物化视图' WHEN 'f' THEN '外部表' WHEN 'p' THEN '分区表' ELSE relkind END AS object_type, COUNT(*) AS count FROM pg_class WHERE relnamespace = (SELECT oid FROM pg_namespace WHERE nspname = 'public') GROUP BY relkind ORDER BY count DESC".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "pg_class.relkind 标识对象类型；r=普通表, i=索引, v=视图, m=物化视图, p=分区表；评估备份复杂度和迁移范围".to_string(),
            },
            Exercise {
                id: 6,
                question: "查询 orders 表的列信息（用于生成 COPY 导入模板）".to_string(),
                hint: "information_schema.columns WHERE table_name = 'orders'".to_string(),
                answer_sql: "SELECT column_name, data_type, is_nullable, column_default FROM information_schema.columns WHERE table_name = 'orders' AND table_schema = 'public' ORDER BY ordinal_position".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "information_schema.columns 提供标准列信息；ordinal_position 列顺序；data_type 数据类型；用于生成 COPY 命令和数据迁移脚本".to_string(),
            },
            Exercise {
                id: 7,
                question: "查询当前数据库的配置参数中与备份相关的设置".to_string(),
                hint: "SELECT name, setting FROM pg_settings WHERE name IN ('wal_level', 'archive_mode', 'archive_command', 'max_wal_senders')".to_string(),
                answer_sql: "SELECT name, setting, short_desc FROM pg_settings WHERE name IN ('wal_level', 'archive_mode', 'archive_command', 'max_wal_senders', 'wal_keep_size') ORDER BY name".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "wal_level 至少 replica 才能做基础备份；archive_mode = on 才能归档 WAL；archive_command 指定归档脚本；这些是备份恢复的前提配置".to_string(),
            },
            Exercise {
                id: 8,
                question: "查询数据库中所有外键约束（用于确定数据导入顺序）".to_string(),
                hint: "information_schema.table_constraints + key_column_usage".to_string(),
                answer_sql: "SELECT tc.table_name, kcu.column_name, ccu.table_name AS foreign_table, ccu.column_name AS foreign_column FROM information_schema.table_constraints tc JOIN information_schema.key_column_usage kcu ON tc.constraint_name = kcu.constraint_name JOIN information_schema.constraint_column_usage ccu ON ccu.constraint_name = tc.constraint_name WHERE tc.constraint_type = 'FOREIGN KEY' AND tc.table_schema = 'public' ORDER BY tc.table_name".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "外键决定数据导入顺序：被引用表先导入；users → users_info, orders → order_items；忽略外键顺序会导致插入失败".to_string(),
            },
        ],
    }
}

// ============ L11: 监控与性能调优 ============

fn level_l11() -> Level {
    Level {
        id: 11,
        title: "监控与性能调优".to_string(),
        objective: "掌握 pg_stat 视图、慢查询分析、VACUUM/ANALYZE、连接池配置，理解 PostgreSQL 性能调优方法论".to_string(),
        principle: "\
监控与性能调优
==============

核心监控视图：
  pg_stat_activity    → 连接与查询状态
  pg_stat_user_tables → 表级统计
  pg_stat_user_indexes→ 索引使用统计
  pg_stat_database    → 数据库级统计
  pg_stat_statements  → SQL 执行统计（需扩展）

慢查询分析：
  1. log_min_duration_statement = 1000  -- 记录 >1s 的查询
  2. pg_stat_statements 按 total_time 排序
  3. EXPLAIN ANALYZE 分析执行计划

VACUUM：
  VACUUM        → 回收死行空间（不锁表）
  VACUUM FULL   → 完全回收（锁表，重建表）
  VACUUM ANALYZE → 回收 + 更新统计
  autovacuum    → 自动执行（默认开启）

关键配置：
  shared_buffers     → 共享缓存（建议 25% 内存）
  work_mem           → 排序/哈希内存
  maintenance_work_mem → 维护操作内存
  effective_cache_size → 优化器缓存假设".to_string(),
        design_note: "监控和调优是 DBA 的日常核心工作；本级别通过查询系统视图掌握监控方法".to_string(),
        schema_sql: vec![],
        exercises: vec![
            Exercise {
                id: 1,
                question: "查询当前正在执行的 SQL 语句".to_string(),
                hint: "pg_stat_activity WHERE state = 'active'".to_string(),
                answer_sql: "SELECT pid, now() - query_start AS duration, query FROM pg_stat_activity WHERE state = 'active' AND pid != pg_backend_pid() ORDER BY duration DESC".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "state = 'active' 正在执行；pg_backend_pid() 排除当前查询自身；duration 显示执行时长；这是排查慢查询的第一步".to_string(),
            },
            Exercise {
                id: 2,
                question: "查询等待事件统计".to_string(),
                hint: "pg_stat_activity WHERE wait_event_type IS NOT NULL".to_string(),
                answer_sql: "SELECT wait_event_type, wait_event, COUNT(*) AS wait_count FROM pg_stat_activity WHERE wait_event_type IS NOT NULL AND pid != pg_backend_pid() GROUP BY wait_event_type, wait_event ORDER BY wait_count DESC".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "wait_event_type = 'LWLock' 轻量锁, 'Lock' 重锁, 'IO' 磁盘等待；等待事件是性能瓶颈的信号；IO 等待多说明需要优化查询或增加缓存".to_string(),
            },
            Exercise {
                id: 3,
                question: "查询需要 VACUUM 的表（死行数超过 1000）".to_string(),
                hint: "pg_stat_user_tables WHERE n_dead_tup > 1000".to_string(),
                answer_sql: "SELECT relname, n_live_tup, n_dead_tup, ROUND(n_dead_tup * 100.0 / NULLIF(n_live_tup + n_dead_tup, 0), 2) AS dead_ratio FROM pg_stat_user_tables WHERE n_dead_tup > 1000 ORDER BY n_dead_tup DESC".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "n_dead_tup 死行数，大量 UPDATE/DELETE 后会堆积；dead_ratio 死行占比，超过 10% 需要关注；NULLIF 避免除零".to_string(),
            },
            Exercise {
                id: 4,
                question: "查询当前数据库的关键配置参数".to_string(),
                hint: "pg_settings WHERE name IN ('shared_buffers', 'work_mem', ...)".to_string(),
                answer_sql: "SELECT name, setting, unit, short_desc FROM pg_settings WHERE name IN ('shared_buffers', 'work_mem', 'maintenance_work_mem', 'effective_cache_size', 'max_connections', 'random_page_cost') ORDER BY name".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "shared_buffers 共享缓存大小；work_mem 排序/哈希操作内存；effective_cache_size 告诉优化器可用缓存总量；这些是调优最常调整的参数".to_string(),
            },
            Exercise {
                id: 5,
                question: "查询每个表的顺序扫描次数与索引扫描次数".to_string(),
                hint: "pg_stat_user_tables，seq_scan vs idx_scan".to_string(),
                answer_sql: "SELECT relname, seq_scan, idx_scan, CASE WHEN seq_scan + idx_scan > 0 THEN ROUND(seq_scan * 100.0 / (seq_scan + idx_scan), 2) ELSE 0 END AS seq_scan_ratio FROM pg_stat_user_tables ORDER BY seq_scan DESC".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "seq_scan 全表扫描次数，idx_scan 索引扫描次数；seq_scan_ratio 高说明缺少索引或查询未走索引；大表高 seq_scan_ratio 需要优化".to_string(),
            },
            Exercise {
                id: 6,
                question: "查询数据库的事务提交与回滚统计".to_string(),
                hint: "pg_stat_database，xact_commit / xact_rollback".to_string(),
                answer_sql: "SELECT datname, xact_commit, xact_rollback, CASE WHEN xact_commit + xact_rollback > 0 THEN ROUND(xact_rollback * 100.0 / (xact_commit + xact_rollback), 2) ELSE 0 END AS rollback_ratio FROM pg_stat_database WHERE datname = current_database()".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "xact_commit 提交次数，xact_rollback 回滚次数；rollback_ratio 回滚率，超过 5% 需要排查应用逻辑；高回滚率浪费数据库资源".to_string(),
            },
            Exercise {
                id: 7,
                question: "查询临时文件使用情况（大查询溢出到磁盘）".to_string(),
                hint: "pg_stat_database，temp_files / temp_bytes".to_string(),
                answer_sql: "SELECT datname, temp_files, pg_size_pretty(temp_bytes) AS temp_size FROM pg_stat_database WHERE datname = current_database()".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "temp_files 临时文件数量，temp_bytes 临时文件大小；work_mem 不够时排序/哈希溢出到磁盘；临时文件多说明需要增大 work_mem".to_string(),
            },
            Exercise {
                id: 8,
                question: "查询所有已安装的 PostgreSQL 扩展".to_string(),
                hint: "pg_available_extensions 或 pg_extension".to_string(),
                answer_sql: "SELECT name, default_version, installed_version, comment FROM pg_available_extensions ORDER BY name".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "pg_available_extensions 列出所有可用扩展；installed_version 非空表示已安装；常用扩展：pg_stat_statements, uuid-ossp, pg_trgm".to_string(),
            },
        ],
    }
}

// ============ L12: 分区与高可用 ============

fn level_l12() -> Level {
    Level {
        id: 12,
        title: "分区与高可用".to_string(),
        objective: "掌握表分区策略、复制原理、故障切换、读写分离，理解 PostgreSQL 高可用架构".to_string(),
        principle: "\
分区与高可用
============

表分区（Partitioning）：
  将大表拆分为多个物理小表，对应用透明

分区策略：
  RANGE  → 按范围（日期最常见）
  LIST   → 按枚举值（地区、类型）
  HASH   → 按哈希均匀分布

语法：
  CREATE TABLE parent (...) PARTITION BY RANGE (col);
  CREATE TABLE child_2026_06 PARTITION OF parent
    FOR VALUES FROM ('2026-06-01') TO ('2026-07-01');

高可用架构：
  流复制（Streaming Replication）
    主库 → 备库（异步/同步）
    读写分离：写主库，读备库

  逻辑复制（Logical Replication）
    发布/订阅模式，可选择性复制表

关键概念：
• 分区裁剪：查询只扫描相关分区
• 分区键建议与查询条件对齐
• 热数据/冷数据分区可降低存储成本
• 同步复制保证零数据丢失但影响性能
• 自动故障切换需要 Patroni 等工具".to_string(),
        design_note: "分区和高可用是 DBA 高级技能，理解原理比操作更重要；本级别通过查询系统视图理解分区和复制状态".to_string(),
        schema_sql: vec![],
        exercises: vec![
            Exercise {
                id: 1,
                question: "查询当前数据库中是否有分区表".to_string(),
                hint: "pg_class WHERE relkind = 'p'".to_string(),
                answer_sql: "SELECT relname FROM pg_class WHERE relkind = 'p' AND relnamespace = (SELECT oid FROM pg_namespace WHERE nspname = 'public')".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "relkind = 'p' 表示分区表（父表）；分区表本身不存数据，数据在子分区中；查询分区表时优化器自动裁剪无关分区".to_string(),
            },
            Exercise {
                id: 2,
                question: "查询所有表的继承关系（分区表底层机制）".to_string(),
                hint: "pg_inherits".to_string(),
                answer_sql: "SELECT parent.relname AS parent_table, child.relname AS child_table FROM pg_inherits i JOIN pg_class parent ON i.inhparent = parent.oid JOIN pg_class child ON i.inhrelid = child.oid ORDER BY parent.relname, child.relname".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "pg_inherits 记录表继承关系；分区表底层使用继承机制；每个分区是父表的子表；了解继承关系有助于理解分区结构".to_string(),
            },
            Exercise {
                id: 3,
                question: "查询流复制状态（主库视角）".to_string(),
                hint: "pg_stat_replication".to_string(),
                answer_sql: "SELECT pid, usename, application_name, client_addr, state, sync_state, sent_lsn, write_lsn, flush_lsn, replay_lsn FROM pg_stat_replication".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "pg_stat_replication 在主库上查看复制状态；state = 'streaming' 表示正常复制；sync_state = 'sync' 同步, 'async' 异步；LSN 差值表示复制延迟".to_string(),
            },
            Exercise {
                id: 4,
                question: "查询备库的恢复状态（备库视角）".to_string(),
                hint: "pg_stat_wal_receiver".to_string(),
                answer_sql: "SELECT pid, status, sender_host, sender_port, flushed_lsn, latest_end_lsn FROM pg_stat_wal_receiver".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "pg_stat_wal_receiver 在备库上查看 WAL 接收状态；status = 'streaming' 正常；flushed_lsn 和 latest_end_lsn 差值表示接收延迟".to_string(),
            },
            Exercise {
                id: 5,
                question: "查询复制延迟（字节差值）".to_string(),
                hint: "pg_current_wal_lsn() - replay_lsn".to_string(),
                answer_sql: "SELECT client_addr, application_name, pg_wal_lsn_diff(pg_current_wal_lsn(), replay_lsn) AS replay_lag_bytes, state FROM pg_stat_replication".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "pg_wal_lsn_diff 计算两个 LSN 的字节差值；replay_lag_bytes 是备库重放延迟的字节数；延迟过大需要排查网络或备库负载".to_string(),
            },
            Exercise {
                id: 6,
                question: "查询逻辑复制的发布信息".to_string(),
                hint: "pg_publication".to_string(),
                answer_sql: "SELECT pubname, pubowner::regrole, pubinsert, pubupdate, pubdelete, pubtruncate FROM pg_publication".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "pg_publication 列出逻辑复制的发布；pubinsert/pubupdate/pubdelete 控制哪些 DML 操作被复制；逻辑复制可选择性复制表和操作".to_string(),
            },
            Exercise {
                id: 7,
                question: "查询逻辑复制的订阅信息".to_string(),
                hint: "pg_subscription".to_string(),
                answer_sql: "SELECT subname, subconninfo, subpublications, subenabled FROM pg_subscription".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "pg_subscription 列出逻辑复制的订阅；subconninfo 连接信息；subpublications 订阅的发布名；subenabled 是否启用".to_string(),
            },
            Exercise {
                id: 8,
                question: "查询当前数据库是否在恢复模式（判断主备）".to_string(),
                hint: "SELECT pg_is_in_recovery()".to_string(),
                answer_sql: "SELECT pg_is_in_recovery() AS is_standby".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
                explanation: "pg_is_in_recovery() 返回 false 表示主库，true 表示备库；这是判断数据库角色的最简单方法；应用可根据此值实现读写分离".to_string(),
            },
        ],
    }
}
