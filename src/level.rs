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
            levels: vec![],
        },
        Phase {
            id: 3,
            name: "Master 级".to_string(),
            duration: "6 个月".to_string(),
            target_role: "高级开发 / 数据库架构师".to_string(),
            levels: vec![],
        },
        Phase {
            id: 4,
            name: "DBA 级".to_string(),
            duration: "12 个月".to_string(),
            target_role: "中级/高级 DBA".to_string(),
            levels: vec![],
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
            },
            Exercise {
                id: 2,
                question: "查询所有性别为男（gender=1）的用户昵称与手机号".to_string(),
                hint: "WHERE gender = 1 筛选条件".to_string(),
                answer_sql: "SELECT nickname, phone FROM users_info WHERE gender = 1".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
            },
            Exercise {
                id: 3,
                question: "新增一条用户扩展信息（id=9，昵称\"测试用户\"，性别2，手机号13900000000，积分0）".to_string(),
                hint: "INSERT INTO users_info (id, nickname, gender, phone, points) VALUES (...)".to_string(),
                answer_sql: "INSERT INTO users_info (id, nickname, gender, phone, points) VALUES (9, '测试用户', 2, '13900000000', 0)".to_string(),
                validate_type: ValidateType::RowCount(1),
                example_sql: None,
            },
            Exercise {
                id: 4,
                question: "将 id=1 的用户积分增加 50，同时更新 update_time 为当前时间".to_string(),
                hint: "UPDATE ... SET points = points + 50, update_time = CURRENT_TIMESTAMP WHERE id = 1".to_string(),
                answer_sql: "UPDATE users_info SET points = points + 50, update_time = CURRENT_TIMESTAMP WHERE id = 1".to_string(),
                validate_type: ValidateType::RowCount(1),
                example_sql: None,
            },
            Exercise {
                id: 5,
                question: "逻辑删除 id=9 的用户（将 is_deleted 设为 1）".to_string(),
                hint: "UPDATE users_info SET is_deleted = 1 WHERE id = 9".to_string(),
                answer_sql: "UPDATE users_info SET is_deleted = 1 WHERE id = 9".to_string(),
                validate_type: ValidateType::RowCount(1),
                example_sql: None,
            },
            Exercise {
                id: 6,
                question: "查询昵称包含 \"loco\" 的用户 id 与昵称".to_string(),
                hint: "WHERE nickname LIKE '%loco%'".to_string(),
                answer_sql: "SELECT id, nickname FROM users_info WHERE nickname LIKE '%loco%'".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
            },
            Exercise {
                id: 7,
                question: "查询积分大于 50 的用户数量".to_string(),
                hint: "SELECT COUNT(*) ... WHERE points > 50".to_string(),
                answer_sql: "SELECT COUNT(*) AS cnt FROM users_info WHERE points > 50".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
            },
            Exercise {
                id: 8,
                question: "分页查询用户列表，第 1 页，每页 5 条，按积分从高到低排序".to_string(),
                hint: "ORDER BY points DESC LIMIT 5 OFFSET 0".to_string(),
                answer_sql: "SELECT id, nickname, points FROM users_info WHERE is_deleted = 0 ORDER BY points DESC LIMIT 5 OFFSET 0".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
            },
            Exercise {
                id: 9,
                question: "统计男女用户的平均积分分别是多少".to_string(),
                hint: "GROUP BY gender，AVG(points)".to_string(),
                answer_sql: "SELECT gender, AVG(points) AS avg_points FROM users_info GROUP BY gender".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
            },
            Exercise {
                id: 10,
                question: "联表查询所有已删除用户的邮箱与昵称".to_string(),
                hint: "JOIN users 表，WHERE is_deleted = 1".to_string(),
                answer_sql: "SELECT u.email, ui.nickname FROM users u JOIN users_info ui ON u.id = ui.id WHERE ui.is_deleted = 1".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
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
            },
            Exercise {
                id: 2,
                question: "查询所有已支付的订单，及对应的用户手机号".to_string(),
                hint: "WHERE order_status = 2（已支付），JOIN users_info 获取手机号".to_string(),
                answer_sql: "SELECT o.order_no, o.total_amount, ui.phone FROM orders o JOIN users_info ui ON o.user_id = ui.id WHERE o.order_status = 2".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
            },
            Exercise {
                id: 3,
                question: "统计每个用户的订单总金额，按金额从高到低排序".to_string(),
                hint: "GROUP BY user_id，SUM(total_amount)，ORDER BY SUM DESC".to_string(),
                answer_sql: "SELECT ui.nickname, SUM(o.total_amount) AS total FROM orders o JOIN users_info ui ON o.user_id = ui.id GROUP BY o.user_id, ui.nickname ORDER BY total DESC".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
            },
            Exercise {
                id: 4,
                question: "查询订单数量超过 2 笔的用户 id 与昵称".to_string(),
                hint: "GROUP BY + HAVING COUNT(*) > 2".to_string(),
                answer_sql: "SELECT o.user_id, ui.nickname, COUNT(*) AS order_count FROM orders o JOIN users_info ui ON o.user_id = ui.id GROUP BY o.user_id, ui.nickname HAVING COUNT(*) > 2".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
            },
            Exercise {
                id: 5,
                question: "查询 2026 年 6 月创建的所有订单总金额".to_string(),
                hint: "WHERE create_time >= '2026-06-01' AND create_time < '2026-07-01'，SUM(total_amount)".to_string(),
                answer_sql: "SELECT SUM(total_amount) AS june_total FROM orders WHERE create_time >= '2026-06-01' AND create_time < '2026-07-01'".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
            },
            Exercise {
                id: 6,
                question: "查询从未下过单的用户列表".to_string(),
                hint: "LEFT JOIN orders，WHERE order_id IS NULL，或用 NOT IN 子查询".to_string(),
                answer_sql: "SELECT u.id, ui.nickname, u.email FROM users u JOIN users_info ui ON u.id = ui.id WHERE u.id NOT IN (SELECT DISTINCT user_id FROM orders)".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
            },
            Exercise {
                id: 7,
                question: "统计每个订单状态的订单数量与总金额".to_string(),
                hint: "GROUP BY order_status，COUNT(*) + SUM(total_amount)".to_string(),
                answer_sql: "SELECT order_status, COUNT(*) AS order_count, SUM(total_amount) AS status_total FROM orders GROUP BY order_status ORDER BY order_status".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
            },
            Exercise {
                id: 8,
                question: "查询金额最高的 3 笔订单，及对应的用户信息".to_string(),
                hint: "ORDER BY total_amount DESC LIMIT 3，JOIN 用户表".to_string(),
                answer_sql: "SELECT o.order_no, o.total_amount, ui.nickname, u.email FROM orders o JOIN users_info ui ON o.user_id = ui.id JOIN users u ON o.user_id = u.id ORDER BY o.total_amount DESC LIMIT 3".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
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
            },
            Exercise {
                id: 2,
                question: "查询每个用户累计购买的商品总数量".to_string(),
                hint: "JOIN orders + order_items，GROUP BY user_id，SUM(quantity)".to_string(),
                answer_sql: "SELECT o.user_id, ui.nickname, SUM(oi.quantity) AS total_quantity FROM orders o JOIN order_items oi ON o.id = oi.order_id JOIN users_info ui ON o.user_id = ui.id GROUP BY o.user_id, ui.nickname".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
            },
            Exercise {
                id: 3,
                question: "查询销量最高的 5 个商品名称与销量".to_string(),
                hint: "GROUP BY product_id，SUM(quantity) DESC，LIMIT 5".to_string(),
                answer_sql: "SELECT p.product_name, SUM(oi.quantity) AS sales_volume FROM order_items oi JOIN products p ON oi.product_id = p.id GROUP BY p.id, p.product_name ORDER BY sales_volume DESC LIMIT 5".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
            },
            Exercise {
                id: 4,
                question: "查询购买过商品 id=1 的所有用户邮箱".to_string(),
                hint: "JOIN orders + order_items + users，WHERE product_id = 1，DISTINCT".to_string(),
                answer_sql: "SELECT DISTINCT u.email FROM users u JOIN orders o ON u.id = o.user_id JOIN order_items oi ON o.id = oi.order_id WHERE oi.product_id = 1".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
            },
            Exercise {
                id: 5,
                question: "从明细表汇总每个订单的实际总金额，与订单表总金额做对比校验".to_string(),
                hint: "SUM(subtotal) GROUP BY order_id，JOIN orders 对比 total_amount".to_string(),
                answer_sql: "SELECT o.id AS order_id, o.total_amount AS order_total, SUM(oi.subtotal) AS items_total, o.total_amount - SUM(oi.subtotal) AS diff FROM orders o JOIN order_items oi ON o.id = oi.order_id GROUP BY o.id, o.total_amount ORDER BY o.id".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
            },
            Exercise {
                id: 6,
                question: "查询每个分类下的商品数量与平均价格".to_string(),
                hint: "GROUP BY category_id，COUNT(*) + AVG(price)".to_string(),
                answer_sql: "SELECT category_id, COUNT(*) AS product_count, ROUND(AVG(price), 2) AS avg_price FROM products WHERE is_deleted = 0 GROUP BY category_id ORDER BY category_id".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
            },
            Exercise {
                id: 7,
                question: "查询已完成订单中，总消费金额最高的 10 个用户".to_string(),
                hint: "WHERE order_status = 4，GROUP BY user_id，SUM DESC，LIMIT 10".to_string(),
                answer_sql: "SELECT o.user_id, ui.nickname, SUM(o.total_amount) AS total_spent FROM orders o JOIN users_info ui ON o.user_id = ui.id WHERE o.order_status = 4 GROUP BY o.user_id, ui.nickname ORDER BY total_spent DESC LIMIT 10".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
            },
            Exercise {
                id: 8,
                question: "查询库存小于 10 的商品列表".to_string(),
                hint: "WHERE stock < 10 AND is_deleted = 0".to_string(),
                answer_sql: "SELECT id, product_name, price, stock FROM products WHERE stock < 10 AND is_deleted = 0 ORDER BY stock ASC".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
            },
            Exercise {
                id: 9,
                question: "按日期分组，统计每天的订单数与销售额".to_string(),
                hint: "DATE(create_time)，COUNT(*) + SUM(total_amount)，GROUP BY 日期".to_string(),
                answer_sql: "SELECT DATE(create_time) AS order_date, COUNT(*) AS order_count, SUM(total_amount) AS daily_sales FROM orders GROUP BY DATE(create_time) ORDER BY order_date".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
            },
            Exercise {
                id: 10,
                question: "输出用户消费报表：包含用户 id、昵称、订单总数、消费总金额、购买商品种类数".to_string(),
                hint: "多表 JOIN + GROUP BY，COUNT(DISTINCT product_id) 计算种类数".to_string(),
                answer_sql: "SELECT o.user_id, ui.nickname, COUNT(DISTINCT o.id) AS order_count, SUM(o.total_amount) AS total_spent, COUNT(DISTINCT oi.product_id) AS product_types FROM orders o JOIN users_info ui ON o.user_id = ui.id JOIN order_items oi ON o.id = oi.order_id GROUP BY o.user_id, ui.nickname ORDER BY total_spent DESC".to_string(),
                validate_type: ValidateType::ResultSet,
                example_sql: None,
            },
        ],
    }
}
