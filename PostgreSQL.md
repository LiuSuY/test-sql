# PostgreSQL 从入门到DBA 分级学习实战手册

## 一、设计理念

1. **场景连贯**：基于用户体系扩展电商业务场景，贴合真实项目逻辑，所有语法适配 PostgreSQL

2. **渐进式难度**：从单表 CRUD → 多表关联 → 高级查询 → 性能优化 → 运维架构，完全符合认知曲线

3. **业务驱动**：所有练习对应真实工作需求，拒绝无效语法练习，学完可直接落地到项目

4. **能力可量化**：4 大阶段 12 个级别，每个级别有明确能力目标与验收标准，学习进度可追踪

5. **开发 \+ 运维双覆盖**：前 6 个月侧重开发侧 SQL 能力与架构设计，后 6 个月侧重 DBA 侧运维与高可用建设

---

## 二、整体学习路径与时间规划

|阶段|级别|累计时长|核心能力目标|对应岗位能力|
|---|---|---|---|---|
|入门级|L1\-L3|1 个月|熟练书写 CRUD、条件查询、多表关联，完成 80% 日常业务查询|初级开发 / 数据运营|
|精通级|L4\-L6|3 个月|掌握库表设计、复杂查询、事务、索引基础，能独立完成中小型业务库设计|中级开发 / 数据分析师|
|Master 级|L7\-L9|6 个月|精通索引优化、事务锁机制、分库分表设计，能解决生产级性能问题|高级开发 / 数据库架构师|
|DBA 级|L10\-L12|12 个月|掌握备份恢复、高可用架构、全链路调优、故障排查，能独立运维生产级数据库集群|中级 / 高级 DBA|

---

## 三、分阶段库表设计与分级练习

全程以电商业务为贯穿场景，基于用户表逐步扩展，所有语法兼容 PostgreSQL。

### 阶段一：入门级（L1\-L3，累计 1 个月）

**阶段目标**：吃透 SQL 基础语法，独立完成绝大多数业务查询需求

#### L1：单表 CRUD 与基础查询（第 1 周）

**学习目标**：掌握四大 DML 语法，熟练处理单表条件筛选、排序、分页、聚合统计
**依赖表**：用户主表 `users` \+ 用户扩展表 `users_info`（现有环境直接复用）
**设计说明**：单表是 SQL 学习的基础，复用已有表降低入门门槛，同时巩固表结构认知

**实战练习案例（10 题）**

1. 查询所有用户的 id、邮箱、姓名，按注册时间倒序排列。

2. 查询所有性别为男（gender=1）的用户昵称与手机号。

3. 新增一条用户扩展信息（id=2，昵称 “测试用户”，性别 2，手机号 13900000000，积分 0）。

4. 将 id=1 的用户积分增加 50，同时更新 update\_time 为当前时间。

5. 逻辑删除 id=2 的用户（将 is\_deleted 设为 1）。

6. 查询昵称包含 “loco” 的用户 id 与昵称。

7. 查询积分大于 50 的用户数量。

8. 分页查询用户列表，第 1 页，每页 5 条，按积分从高到低排序。

9. 统计男女用户的平均积分分别是多少。

10. 联表查询所有已删除用户的邮箱与昵称。

#### L2：一对多关联与聚合统计（第 2 周）

**学习目标**：掌握 JOIN 关联、GROUP BY 聚合、子查询，理解一对多关系模型
**新增表：订单表 ****`orders`**

```sql
CREATE TABLE orders (
    id bigint PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    user_id bigint NOT NULL,
    order_no varchar(32) UNIQUE NOT NULL,
    total_amount numeric(10,2) NOT NULL DEFAULT 0,
    order_status smallint NOT NULL DEFAULT 1,
    create_time timestamp with time zone DEFAULT CURRENT_TIMESTAMP,
    update_time timestamp with time zone DEFAULT CURRENT_TIMESTAMP,
    is_deleted smallint DEFAULT 0
);

CREATE INDEX idx_orders_user_id ON orders(user_id);
CREATE INDEX idx_orders_status ON orders(order_status);
```

**字段说明**：order\_status 1 = 待支付 2 = 已支付 3 = 已发货 4 = 已完成 5 = 已取消
**设计说明**：用户 \- 订单是最经典的一对多业务关系，覆盖 80% 业务关联场景，可同时练习聚合统计、状态筛选等高频操作

**实战练习案例（8 题）**

1. 查询每个用户的所有订单号与订单金额，展示用户名、邮箱。

2. 查询所有已支付的订单，及对应的用户手机号。

3. 统计每个用户的订单总金额，按金额从高到低排序。

4. 查询订单数量超过 2 笔的用户 id 与昵称。

5. 查询 2026 年 6 月创建的所有订单总金额。

6. 查询从未下过单的用户列表。

7. 统计每个订单状态的订单数量与总金额。

8. 查询金额最高的 3 笔订单，及对应的用户信息。

#### L3：多表关联与综合查询（第 3\-4 周，含阶段复习）

**学习目标**：掌握三表及以上关联、多维度统计，完成入门阶段综合验收
**新增表：商品表 ****`products`**** \+ 订单明细表 ****`order_items`**

```sql
-- 商品表
CREATE TABLE products (
    id bigint PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    product_name varchar(100) NOT NULL,
    category_id bigint,
    price numeric(10,2) NOT NULL,
    stock int NOT NULL DEFAULT 0,
    create_time timestamp with time zone DEFAULT CURRENT_TIMESTAMP,
    is_deleted smallint DEFAULT 0
);

-- 订单明细表
CREATE TABLE order_items (
    id bigint PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    order_id bigint NOT NULL REFERENCES orders(id),
    product_id bigint NOT NULL REFERENCES products(id),
    quantity int NOT NULL DEFAULT 1,
    unit_price numeric(10,2) NOT NULL,
    subtotal numeric(10,2) NOT NULL
);

CREATE INDEX idx_order_items_order ON order_items(order_id);
CREATE INDEX idx_order_items_product ON order_items(product_id);
```

**设计说明**：订单 \- 商品为多对多关系，通过中间表拆解是关系型数据库的核心设计模式；三表关联是业务开发高频场景，练完可覆盖绝大多数业务查询需求

**实战练习案例（10 题）**

1. 查询 id=1 的订单包含的所有商品名称、数量、单价。

2. 查询每个用户累计购买的商品总数量。

3. 查询销量最高的 5 个商品名称与销量。

4. 查询购买过商品 id=1 的所有用户邮箱。

5. 从明细表汇总每个订单的实际总金额，与订单表总金额做对比校验。

6. 查询每个分类下的商品数量与平均价格。

7. 查询已完成订单中，总消费金额最高的 10 个用户。

8. 查询库存小于 10 的商品列表。

9. 按日期分组，统计每天的订单数与销售额。

10. 输出用户消费报表：包含用户 id、昵称、订单总数、消费总金额、购买商品种类数。

---

### 阶段二：精通级（L4\-L6，累计 3 个月）

**阶段目标**：掌握数据库设计原理、高级查询语法、数据库编程对象，具备独立设计中小型业务库的能力

#### L4：高级查询与窗口函数（第 5\-6 周）

**学习目标**：掌握窗口函数、CTE、复杂子查询，解决复杂统计分析需求
**依赖表**：沿用现有所有表，补充百万级测试数据
**设计说明**：窗口函数是中高级开发的分水岭，可解决排名、环比、分组 TOPN 等普通 SQL 难以实现的统计需求，是数据分析与复杂业务的核心技能

**实战练习案例（9 题）**

1. 对所有用户按积分进行排名，输出排名、用户昵称、积分。

2. 查询每个订单状态下，金额最高的前 2 笔订单。

3. 计算每天的销售额，及环比上一天的增长率。

4. 查询每个用户的第二笔订单信息。

5. 对商品按分类分组，计算每个商品在分类内的价格排名。

6. 用 CTE（公用表表达式）查询消费前 10 的用户的所有订单。

7. 查询积分超过全体用户平均积分的用户列表。

8. 计算每个用户的订单金额累计求和（按订单时间排序）。

9. 统计连续 3 天都有订单的用户。

#### L5：库表设计与事务基础（第 7\-8 周）

**学习目标**：理解三大范式、约束设计、事务 ACID，能独立设计规范的业务库
**新增表：商品分类表、用户地址表、商品评论表**

```sql
-- 商品分类表（树形结构）
CREATE TABLE product_category (
    id bigint PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    parent_id bigint DEFAULT 0,
    category_name varchar(50) NOT NULL,
    sort int DEFAULT 0
);

-- 用户地址表
CREATE TABLE user_address (
    id bigint PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    user_id bigint NOT NULL REFERENCES users(id),
    receiver varchar(50) NOT NULL,
    phone varchar(20) NOT NULL,
    province varchar(30),
    city varchar(30),
    detail_address text,
    is_default smallint DEFAULT 0
);

-- 商品评论表
CREATE TABLE product_review (
    id bigint PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    product_id bigint NOT NULL REFERENCES products(id),
    user_id bigint NOT NULL REFERENCES users(id),
    rating smallint NOT NULL,
    content text,
    create_time timestamp with time zone DEFAULT CURRENT_TIMESTAMP
);
```

**设计说明**：分类表体现树形结构设计，地址表体现一对多附属实体，评论表体现多对多业务延伸，覆盖常见表关系设计；通过多表设计练习，理解范式与反范式的取舍

**实战练习案例（8 题）**

1. 分析现有表结构，说明哪些符合第三范式，哪些做了反范式设计，说明原因。

2. 给订单表添加外键约束，关联用户表。

3. 设计场景演示事务的原子性：下单扣库存，任意一步失败则全部回滚。

4. 给商品表添加唯一约束，保证商品名称不重复。

5. 设计用户默认地址逻辑，保证一个用户只有一个默认地址。

6. 用事务模拟：创建订单 → 扣减库存 → 增加用户积分，三步同时成功或同时失败。

7. 分析现有表的索引设计是否合理，补充缺失的索引。

8. 独立设计购物车表，写出完整建表语句与约束。

#### L6：数据库编程对象（第 9\-12 周，含综合项目）

**学习目标**：掌握视图、存储过程、触发器、函数，实现业务逻辑下沉到数据库
**设计说明**：数据库编程对象可简化重复查询、实现数据自动校验与同步，是中高级开发的必备技能

**实战练习案例（9 题）**

1. 创建用户消费视图 `v_user_consume`，包含用户 id、昵称、订单总数、总消费金额。

2. 创建存储过程，传入用户 id，返回该用户的所有订单信息。

3. 创建触发器：当订单状态更新为 “已完成” 时，自动给对应用户增加订单金额 1% 的积分。

4. 创建自定义函数，传入订单 id，计算该订单的实付总金额。

5. 创建物化视图，统计每天的销售数据，对比普通视图的性能差异。

6. 编写存储过程，实现批量插入 1000 条测试订单数据。

7. 创建公开用户视图，屏蔽密码、api\_key 等敏感字段，供业务查询使用。

8. 设计触发器，实现数据更新时自动刷新 `update_time` 字段。

9. 综合项目：基于现有表完成完整下单流程，包含参数校验、库存扣减、订单创建、积分增加，用事务 \+ 存储过程实现。

---

### 阶段三：Master 级（L7\-L9，累计 6 个月）

**阶段目标**：精通数据库性能优化、并发控制、架构设计，解决生产级复杂问题

#### L7：索引原理与查询优化（第 13\-16 周）

**学习目标**：理解索引底层原理、看懂执行计划、定位并优化慢查询，掌握索引设计方法论
**设计说明**：索引优化是数据库性能优化的核心，90% 的线上性能问题都可通过索引优化解决，是高级开发和 DBA 的分水岭

**实战练习案例（10 题）**

1. 用 `EXPLAIN ANALYZE` 分析一条慢查询 SQL，解读执行计划的每个节点含义。

2. 给订单表设计联合索引，优化 “按用户 \+ 状态 \+ 时间范围” 的查询。

3. 演示模糊查询 `%xxx` 无法走索引的原因，给出优化方案。

4. 找出当前库中未走索引的查询，分析原因并逐一优化。

5. 演示索引失效的 5 种常见场景（隐式转换、函数、or、范围查询右边等）。

6. 生成百万级测试数据，对比同一条查询有无索引的执行速度差异。

7. 验证联合索引的最左前缀原则：设计 3 字段联合索引，测试 3 种查询条件是否走索引。

8. 解释回表查询与覆盖索引，给出一个覆盖索引优化的实际案例。

9. 清理库中冗余、重复的索引，说明删除理由。

10. 总结一套电商场景的索引设计规范。

#### L8：事务深度与并发锁机制（第 17\-20 周）

**学习目标**：理解事务隔离级别、MVCC 原理、锁机制，解决并发场景下的数据一致性问题
**设计说明**：高并发下的数据一致性是生产环境的核心难点，直接决定能否处理线上并发故障，是 Master 级的核心标志

**实战练习案例（8 题）**

1. 分别演示四种事务隔离级别的现象：脏读、不可重复读、幻读。

2. 解释 PostgreSQL 的 MVCC 实现原理，演示事务快照的可见性规则。

3. 模拟库存超卖场景，用悲观锁解决并发扣减问题。

4. 用乐观锁（版本号）实现库存扣减，对比悲观锁的适用场景。

5. 演示行锁、表锁、间隙锁的触发场景与区别。

6. 模拟死锁场景，分析死锁日志并给出根治方案。

7. 分析当前下单流程在哪个隔离级别下运行最合理，说明原因。

8. 设计秒杀场景的 SQL 方案，保证高并发下不超卖且性能达标。

#### L9：分库分表与数据架构设计（第 21\-24 周）

**学习目标**：掌握分库分表、表分区、数据归档，设计千万级以上数据的数据库架构
**设计说明**：数据量达到千万、亿级时，单表单库会出现性能瓶颈，分库分表、分区是大型系统的必备架构能力

**实战练习案例（9 题）**

1. 用 PostgreSQL 表分区功能，将订单表按月份做范围分区。

2. 设计订单表水平分表方案：按用户 id 哈希分表，写出分表规则与路由逻辑。

3. 设计垂直分库方案：将用户、订单、商品拆分到不同库，说明拆分依据。

4. 编写数据归档 SQL：将 1 年前的历史订单迁移到历史表，保证业务无感知。

5. 对比表分区与水平分表的优缺点，分别说明适用场景。

6. 设计读写分离架构方案，说明主从库的职责与数据同步方式。

7. 设计操作日志表的分表方案，支撑每天千万级数据写入。

8. 分析分库分表带来的问题：跨库关联、分布式事务、分页查询，给出对应解决方案。

9. 综合：为现有电商库设计千万级数据量的架构方案，包含分库分表、索引、缓存、归档策略。

---

### 阶段四：DBA 级（L10\-L12，累计 12 个月）

**阶段目标**：掌握数据库全生命周期运维，从部署、备份、高可用到性能调优、故障排查，独立运维生产级集群

#### L10：日常运维与备份恢复（第 25\-32 周，2 个月）

**学习目标**：掌握用户权限管理、备份恢复、日常巡检，胜任基础 DBA 工作
**设计说明**：备份恢复是 DBA 的底线，权限管理是安全基础，日常运维是 DBA 的核心日常工作

**实战练习案例（10 题）**

1. 创建 3 类数据库用户：只读用户、读写用户、管理员用户，分别授予对应权限。

2. 用 `pg_dump` 全量备份电商库，再用备份文件恢复到测试库。

3. 设计增量备份方案，基于 WAL 日志实现时间点恢复（PITR）。

4. 编写日常巡检 SQL：检查连接数、表空间、慢查询、失效索引。

5. 演示字段级权限控制：限制用户只能访问指定表的指定字段。

6. 设计数据库备份策略：全量 \+ 增量结合，说明备份频率、保留时长。

7. 模拟误删表数据，用备份恢复到误删前 1 分钟的数据。

8. 完成 PostgreSQL 小版本升级，演示升级步骤与回滚方案。

9. 调整数据库核心参数：连接数、共享内存、工作内存，说明调整依据。

10. 编写数据库日常运维手册，包含每日、每周、每月巡检内容。

#### L11：高可用架构与主从复制（第 33\-40 周，2 个月）

**学习目标**：掌握主从复制搭建、读写分离、高可用切换，保障数据库服务可用性
**设计说明**：生产环境不能单点故障，高可用架构是 DBA 的核心能力，直接决定业务稳定性

**实战练习案例（8 题）**

1. 搭建一主一从的 PostgreSQL 流复制集群，验证主从数据同步。

2. 基于 Patroni 配置主从自动切换，模拟主库宕机，验证从库自动提升。

3. 搭建一主多从架构，设计读写分离方案，分配读请求到从库。

4. 排查并优化主从延迟问题，给出降低主从延迟的完整方案。

5. 设计双主架构方案，说明适用场景与潜在风险。

6. 模拟主库磁盘损坏，演练从库接管业务的完整流程。

7. 部署 PgBouncer 连接池，优化数据库连接性能。

8. 设计支持 99\.99% 可用性的数据库架构方案，说明每个组件的作用。

#### L12：全链路性能调优与故障诊断（第 41\-48 周，2 个月）

**学习目标**：掌握全链路调优、核心故障排查、容量规划，成为能独当一面的高级 DBA
**设计说明**：顶级 DBA 的核心价值是解决疑难杂症、做容量规划、保障数据库长期稳定运行，是 DBA 级别的最终验收

**实战练习案例（9 题）**

1. 定位并优化一个 CPU 占用 100% 的慢 SQL，输出完整排查与优化过程。

2. 排查数据库 IO 过高的原因，给出从 SQL 到硬件的全链路优化方案。

3. 模拟连接数打满故障，给出应急处理步骤与长期根治方案。

4. 配置慢查询日志与监控告警，实现慢查询自动发现与通知。

5. 基于当前业务增速，做未来 1 年的数据库容量规划（磁盘、内存、CPU）。

6. 排查数据库死锁频发的问题，给出根治方案。

7. 优化 VACUUM 与 AUTOVACUUM 配置，解决表膨胀问题。

8. 设计数据库监控体系：包含性能、可用性、容量三大维度的核心指标。

9. 综合故障演练：模拟 “数据库响应突然变慢”，完整演示排查思路、定位过程、解决步骤与复盘优化。

---

## 四、每日执行计划与学习建议

### 1\. 每日练习时长

工作日每天保证 **1\.5\-2 小时** 有效练习，周末预留 3\-4 小时做阶段复盘与综合项目。

### 2\. 练习方法

1. 先理解表设计原理，再动手写 SQL，禁止直接背答案

2. 每道题先独立完成，再验证结果，错误内容记录到错题本，周末集中复盘

3. 高级别内容（索引、事务、DBA 运维）必须动手实操，不能只看理论

4. 每个级别结束后，独立完成该级别所有练习题，正确率 90% 以上再进入下一级

### 3\. 环境建议

- 入门 \- 精通阶段：直接使用本地开发库练习即可

- Master\-DBA 阶段：建议使用虚拟机搭建多台服务器，模拟真实生产环境

### 4\. 阶段验收标准

- L3 结束：能独立完成常规业务系统的查询与表设计

- L6 结束：能独立负责中小型项目的数据库设计与开发

- L9 结束：能解决生产环境的性能问题，设计千万级数据架构

- L12 结束：能独立搭建、运维生产级数据库集群，处理核心故障


---

### L9 参考答案（Q8-Q9）

**Q8 解答：分库分表核心问题与解决方案**

分库分表后带来三大核心问题：跨库关联、分布式事务、分页查询。以下逐一分析并给出解决方案。

**1. 跨库关联问题**

```sql
-- ============================================================
-- 问题：用户表在 user_db，订单表在 order_db，无法直接 JOIN
-- 原始 SQL（单库可用，分库后报错）：
--   SELECT u.email, o.order_no FROM users u JOIN orders o ON u.id = o.user_id;
-- ============================================================

-- 方案一：应用层组装（推荐，最通用）
-- 第一步：查询订单表获取 user_id 列表
SELECT user_id, order_no, total_amount
FROM orders
WHERE order_status = 1
LIMIT 20;

-- 第二步：拿到 user_id 列表后，查询用户表
SELECT id, email, nickname
FROM users
WHERE id = ANY(ARRAY[1001, 1002, 1003]);

-- 第三步：应用代码中按 user_id 做 HashMap 关联
-- 优点：通用性强，无侵入；缺点：两次查询，代码复杂度增加

-- 方案二：字段冗余（反范式设计，适合读多写少场景）
-- 在订单表中冗余用户邮箱，避免跨库 JOIN
ALTER TABLE orders ADD COLUMN user_email VARCHAR(255);
ALTER TABLE orders ADD COLUMN user_nickname VARCHAR(64);

-- 冗余字段同步：用户信息变更时通过 MQ 广播更新
UPDATE orders SET user_email = 'new_email@example.com', user_nickname = '新昵称'
WHERE user_id = 1001;

-- 优点：查询简单，性能好；缺点：数据冗余，需保证最终一致性

-- 方案三：全局表（适合小维度表，如分类、字典表）
-- 每个库都保存一份完整的维度表，通过逻辑复制同步
-- 主库发布
CREATE PUBLICATION category_pub FOR TABLE product_category;
-- 从库订阅
CREATE SUBSCRIPTION category_sub
CONNECTION 'host=master port=5432 dbname=ecommerce'
PUBLICATION category_pub;

-- 优点：JOIN 不受影响；缺点：仅适合数据量小、变更少的表

-- 方案四：ER 分片（关联表按相同分片键路由）
-- 订单表和订单明细表都按 user_id 分片，保证同一用户的订单和明细落在同一库
-- 路由规则：order_db_0 = user_id % 2 == 0, order_db_1 = user_id % 2 == 1
-- 这样订单和明细可以在同一库内 JOIN
SELECT o.order_no, oi.product_id, oi.quantity
FROM orders o
JOIN order_items oi ON o.id = oi.order_id
WHERE o.user_id = 1001;  -- 路由到 order_db_1
```

**2. 分布式事务问题**

```sql
-- ============================================================
-- 问题：下单需同时操作用户库（扣积分）和订单库（创建订单）
-- 单库事务无法保证跨库一致性
-- ============================================================

-- 方案一：本地消息表（推荐，最实用）
-- 在订单库创建消息表，保证业务操作和消息记录在同一事务中

CREATE TABLE outbox_messages (
    id          BIGSERIAL PRIMARY KEY,
    topic       VARCHAR(100) NOT NULL,       -- 消息主题
    payload     JSONB NOT NULL,              -- 消息内容
    status      SMALLINT DEFAULT 0,          -- 0=待发送 1=已发送 2=失败
    retry_count SMALLINT DEFAULT 0,          -- 重试次数
    created_at  TIMESTAMPTZ DEFAULT NOW(),
    updated_at  TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_outbox_status ON outbox_messages(status) WHERE status = 0;

-- 下单事务：创建订单 + 写入消息表（同一库事务，保证原子性）
BEGIN;
INSERT INTO orders (user_id, order_no, total_amount, order_status)
VALUES (1001, 'ORD20260617001', 299.00, 1);

INSERT INTO outbox_messages (topic, payload)
VALUES ('deduct_points', '{"user_id": 1001, "points": 3}'::jsonb);
COMMIT;

-- 消息投递服务：轮询未发送消息，投递到 MQ，更新状态
-- 消费端（用户库）收到消息后扣减积分，保证最终一致性

-- 方案二：TCC（Try-Confirm-Cancel，适合资金类强一致性场景）
-- Try 阶段：冻结资源
UPDATE products
SET stock = stock - 2, frozen_stock = frozen_stock + 2
WHERE id = 501 AND stock >= 2;

-- Confirm 阶段：确认扣减
UPDATE products
SET frozen_stock = frozen_stock - 2
WHERE id = 501;

-- Cancel 阶段：回滚释放
UPDATE products
SET stock = stock + 2, frozen_stock = frozen_stock - 2
WHERE id = 501;

-- 方案三：Saga（适合长事务，每个步骤有补偿操作）
-- 正向流程：创建订单 → 扣库存 → 扣积分 → 确认
-- 补偿流程：取消积分 → 恢复库存 → 取消订单
-- 每个步骤都是本地事务，失败时按反序执行补偿
```

**3. 分页查询问题**

```sql
-- ============================================================
-- 问题：跨库分页需要合并多个分片的结果，传统 LIMIT/OFFSET 失效
-- ============================================================

-- 方案一：游标分页（推荐，无深度分页问题）
-- 第一页
SELECT id, order_no, total_amount
FROM orders
WHERE user_id = 1001
ORDER BY id DESC
LIMIT 20;

-- 下一页（用上一页最后一条的 id 作为游标）
SELECT id, order_no, total_amount
FROM orders
WHERE user_id = 1001 AND id < 1800000000000000000  -- 上一页最后一条 id
ORDER BY id DESC
LIMIT 20;

-- 优点：性能稳定，不受页数影响；缺点：不支持跳页

-- 方案二：二次查询法（跨库精确分页）
-- 第一步：各分片查询 LIMIT 5 OFFSET 0，取最小值和最大值
-- 分片1：SELECT * FROM orders_0 ORDER BY id LIMIT 5 OFFSET 0;
-- 分片2：SELECT * FROM orders_1 ORDER BY id LIMIT 5 OFFSET 0;

-- 第二步：用全局最小 id 重新查询，确定各分片实际贡献行数
-- SELECT * FROM orders_0 WHERE id >= 全局最小id ORDER BY id;
-- SELECT * FROM orders_1 WHERE id >= 全局最小id ORDER BY id;

-- 第三步：合并排序，取前 5 条
-- 优点：结果精确；缺点：需要两次查询，实现复杂

-- 方案三：Elasticsearch 辅助分页（适合搜索场景）
-- 将分页需要的字段同步到 ES，用 ES 做分页排序
-- 再用排序后的 id 列表回各分片查详情
-- 优点：支持复杂排序和跳页；缺点：引入 ES 增加运维成本
```

---

**Q9 解答：千万级电商数据库架构方案**

```sql
-- ============================================================
-- 千万级电商数据库完整架构设计
-- 核心思路：分库分表 + 索引优化 + Redis 缓存 + 数据归档
-- ============================================================

-- ==================== 一、分库分表方案 ====================

-- 1. 用户库：2 库 × 4 表，按 user_id % 8 路由
-- user_db_0: users_0(user_id%8=0), users_2(user_id%8=2), users_4(user_id%8=4), users_6(user_id%8=6)
-- user_db_1: users_1(user_id%8=1), users_3(user_id%8=3), users_5(user_id%8=5), users_7(user_id%8=7)

CREATE TABLE users_0 (
    id          BIGINT PRIMARY KEY,
    email       VARCHAR(255) NOT NULL,
    api_key     VARCHAR(64),
    created_at  TIMESTAMPTZ DEFAULT NOW()
);

CREATE TABLE users_info_0 (
    id          BIGINT PRIMARY KEY REFERENCES users_0(id),
    nickname    VARCHAR(64),
    gender      SMALLINT DEFAULT 0,
    phone       VARCHAR(20),
    points      INT DEFAULT 0,
    is_deleted  SMALLINT DEFAULT 0,
    created_at  TIMESTAMPTZ DEFAULT NOW(),
    updated_at  TIMESTAMPTZ DEFAULT NOW()
);

-- 2. 订单库：3 库 × 4 表，按 user_id % 12 路由
-- order_db_0: orders_0(user_id%12=0), orders_3(user_id%12=3), orders_6(user_id%12=6), orders_9(user_id%12=9)
-- order_db_1: orders_1(user_id%12=1), orders_4(user_id%12=4), orders_7(user_id%12=7), orders_10(user_id%12=10)
-- order_db_2: orders_2(user_id%12=2), orders_5(user_id%12=5), orders_8(user_id%12=8), orders_11(user_id%12=11)

CREATE TABLE orders_0 (
    id           BIGINT PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    user_id      BIGINT NOT NULL,
    order_no     VARCHAR(32) UNIQUE NOT NULL,
    total_amount NUMERIC(10,2) NOT NULL DEFAULT 0,
    order_status SMALLINT NOT NULL DEFAULT 1,
    user_email   VARCHAR(255),           -- 冗余字段，避免跨库 JOIN
    user_nickname VARCHAR(64),           -- 冗余字段
    created_at   TIMESTAMPTZ DEFAULT NOW(),
    updated_at   TIMESTAMPTZ DEFAULT NOW(),
    is_deleted   SMALLINT DEFAULT 0
);

-- 订单明细与订单同库同分片（ER 分片）
CREATE TABLE order_items_0 (
    id          BIGINT PRIMARY KEY GENERATED ALWAYS AS IDENTITY,
    order_id    BIGINT NOT NULL,
    product_id  BIGINT NOT NULL,
    quantity    INT NOT NULL DEFAULT 1,
    unit_price  NUMERIC(10,2) NOT NULL,
    subtotal    NUMERIC(10,2) NOT NULL
);

-- 3. 商品库：独立库，不分片（数据量可控，全局表模式）
-- product_db: products, product_category, product_review

-- ==================== 二、索引设计 ====================

-- 订单表索引（支撑游标分页 + 高频查询）
CREATE INDEX idx_orders_0_uid_status_id ON orders_0(user_id, order_status, id DESC);
-- 覆盖索引：查询用户订单列表只需索引扫描，无需回表
CREATE INDEX idx_id_cover ON orders_0(user_id, id DESC)
    INCLUDE (order_no, total_amount, order_status, created_at);

-- 订单明细索引
CREATE INDEX idx_oi_0_order ON order_items_0(order_id);
CREATE INDEX idx_oi_0_product ON order_items_0(product_id);

-- 用户表索引
CREATE UNIQUE INDEX idx_users_0_email ON users_0(email);
CREATE INDEX idx_users_info_0_phone ON users_info_0(phone);

-- ==================== 三、Redis 缓存策略 ====================

-- Cache-Aside 模式（旁路缓存，最常用）
-- 伪代码逻辑：
-- 读：先查 Redis → 未命中则查 DB → 写入 Redis（设 TTL）
-- 写：先更新 DB → 再删除 Redis 缓存

-- 商品详情缓存（热点数据，TTL 30分钟）
-- SET product:501 '{"id":501,"name":"iPhone","price":6999,"stock":100}' EX 1800

-- 库存扣减：Redis 原子操作保证不超卖
-- DECRBY stock:501 2  → 返回剩余库存，<0 则回滚
-- INCRBY stock:501 2  → 回滚恢复

-- Lua 脚本保证原子性（检查库存 + 扣减一步完成）
-- local stock = redis.call('GET', KEYS[1])
-- if tonumber(stock) >= tonumber(ARGV[1]) then
--     return redis.call('DECRBY', KEYS[1], ARGV[1])
-- else
--     return -1
-- end

-- 用户信息缓存
-- SET user:1001 '{"id":1001,"email":"a@b.com","nickname":"test"}' EX 3600

-- ==================== 四、数据归档策略 ====================

-- 订单表按月分区（替代手动归档，更优雅）
CREATE TABLE orders_partitioned (
    id           BIGINT GENERATED ALWAYS AS IDENTITY,
    user_id      BIGINT NOT NULL,
    order_no     VARCHAR(32) UNIQUE NOT NULL,
    total_amount NUMERIC(10,2) NOT NULL DEFAULT 0,
    order_status SMALLINT NOT NULL DEFAULT 1,
    created_at   TIMESTAMPTZ DEFAULT NOW(),
    updated_at   TIMESTAMPTZ DEFAULT NOW(),
    is_deleted   SMALLINT DEFAULT 0
) PARTITION BY RANGE (created_at);

-- 按月创建分区
CREATE TABLE orders_2026_01 PARTITION OF orders_partitioned
    FOR VALUES FROM ('2026-01-01') TO ('2026-02-01');
CREATE TABLE orders_2026_02 PARTITION OF orders_partitioned
    FOR VALUES FROM ('2026-02-01') TO ('2026-03-01');
-- ... 每月一个分区

-- 自动创建未来分区（pg_partman 扩展）
-- CALL partman.create_parent('public.orders_partitioned', 'created_at', '1 month');

-- 冷热分离：1 年以上分区 detach 到冷存储
ALTER TABLE orders_partitioned DETACH PARTITION orders_2025_01;

-- 通过 postgres_fdw 挂载冷库，实现联邦查询
CREATE EXTENSION postgres_fdw;
CREATE SERVER cold_storage FOREIGN DATA WRAPPER postgres_fdw
    OPTIONS (host 'cold-db.internal', dbname 'ecommerce_cold');
CREATE FOREIGN TABLE orders_2025_01 (
    id BIGINT, user_id BIGINT, order_no VARCHAR(32),
    total_amount NUMERIC(10,2), order_status SMALLINT,
    created_at TIMESTAMPTZ, updated_at TIMESTAMPTZ, is_deleted SMALLINT
) SERVER cold_storage OPTIONS (table_name 'orders_2025_01');

-- 验证：冷热数据联合查询对应用透明
SELECT * FROM orders_partitioned WHERE user_id = 1001
UNION ALL
SELECT * FROM orders_2025_01 WHERE user_id = 1001
ORDER BY created_at DESC LIMIT 50;
```

---

### L10 参考答案（Q1-Q10）

**Q1 解答：创建三类数据库用户**

```sql
-- ============================================================
-- 创建三类用户：只读、读写、管理员
-- 原则：最小权限原则，按需授权
-- ============================================================

-- 1. 只读用户（适合数据分析、报表查询）
CREATE ROLE readonly_user WITH LOGIN PASSWORD 'ReadOnly@2026';

-- 授予连接数据库权限
GRANT CONNECT ON DATABASE ecommerce TO readonly_user;

-- 授予所有业务表的 SELECT 权限
GRANT USAGE ON SCHEMA public TO readonly_user;
GRANT SELECT ON ALL TABLES IN SCHEMA public TO readonly_user;

-- 确保未来新建的表也自动授权（可选）
ALTER DEFAULT PRIVILEGES IN SCHEMA public
    GRANT SELECT ON TABLES TO readonly_user;

-- 2. 读写用户（适合应用服务账号）
CREATE ROLE readwrite_user WITH LOGIN PASSWORD 'ReadWrite@2026';

GRANT CONNECT ON DATABASE ecommerce TO readwrite_user;
GRANT USAGE ON SCHEMA public TO readwrite_user;

-- 授予 DML 权限（SELECT + INSERT + UPDATE + DELETE）
GRANT SELECT, INSERT, UPDATE, DELETE ON ALL TABLES IN SCHEMA public TO readwrite_user;

-- 授予序列使用权限（INSERT 时需要）
GRANT USAGE ON ALL SEQUENCES IN SCHEMA public TO readwrite_user;

ALTER DEFAULT PRIVILEGES IN SCHEMA public
    GRANT SELECT, INSERT, UPDATE, DELETE ON TABLES TO readwrite_user;
ALTER DEFAULT PRIVILEGES IN SCHEMA public
    GRANT USAGE ON SEQUENCES TO readwrite_user;

-- 3. 管理员用户（适合 DBA、运维人员）
CREATE ROLE admin_user WITH LOGIN PASSWORD 'Admin@2026' CREATEROLE CREATEDB;

GRANT ALL PRIVILEGES ON DATABASE ecommerce TO admin_user;
GRANT ALL PRIVILEGES ON ALL TABLES IN SCHEMA public TO admin_user;
GRANT ALL PRIVILEGES ON ALL SEQUENCES IN SCHEMA public TO admin_user;

-- 授予 schema 级别的完整权限
GRANT ALL ON SCHEMA public TO admin_user;

ALTER DEFAULT PRIVILEGES IN SCHEMA public
    GRANT ALL ON TABLES TO admin_user;

-- 验证权限
\du readonly_user
\du readwrite_user
\du admin_user

-- 查看具体权限分配
SELECT grantee, table_name, privilege_type
FROM information_schema.table_privileges
WHERE grantee IN ('readonly_user', 'readwrite_user', 'admin_user')
ORDER BY grantee, table_name;
```

---

**Q2 解答：pg_dump 全量备份与恢复**

```bash
# ============================================================
# 全量备份与恢复演练
# ============================================================

# 1. 全量备份（自定义格式，推荐，支持并行恢复）
pg_dump -h localhost -p 5432 -U postgres -Fc ecommerce \
    -f /backup/ecommerce_$(date +%Y%m%d_%H%M%S).dump

# 2. 全量备份（SQL 纯文本格式，可读可编辑）
pg_dump -h localhost -p 5432 -U postgres -Fp ecommerce \
    -f /backup/ecommerce_$(date +%Y%m%d_%H%M%S).sql

# 3. 仅备份表结构（-s/--schema-only）
pg_dump -h localhost -U postgres -s ecommerce \
    -f /backup/ecommerce_schema.sql

# 4. 仅备份数据（-a/--data-only）
pg_dump -h localhost -U postgres -a ecommerce \
    -f /backup/ecommerce_data.sql

# 5. 恢复到测试库（自定义格式）
createdb -h localhost -U postgres ecommerce_test
pg_restore -h localhost -p 5432 -U postgres -d ecommerce_test \
    -j 4 /backup/ecommerce_20260617_100000.dump

# 6. 恢复（SQL 纯文本格式）
psql -h localhost -U postgres -d ecommerce_test \
    -f /backup/ecommerce_20260617_100000.sql

# 7. 验证恢复结果
psql -h localhost -U postgres -d ecommerce_test -c "\dt"
psql -h localhost -U postgres -d ecommerce_test -c "SELECT count(*) FROM users;"
psql -h localhost -U postgres -d ecommerce_test -c "SELECT count(*) FROM orders;"
```

---

**Q3 解答：增量备份与 PITR 时间点恢复**

```bash
# ============================================================
# 基于 WAL 日志的增量备份与 PITR 恢复
# ============================================================

# ---- 第一步：配置 WAL 归档 ----

# 修改 postgresql.conf
# wal_level = replica
# archive_mode = on
# archive_command = 'cp %p /backup/wal_archive/%f'
# max_wal_senders = 3
# wal_keep_size = 1GB

# 重载配置
psql -c "SELECT pg_reload_conf();"

# ---- 第二步：创建基础备份 ----
pg_basebackup -h localhost -U postgres -D /backup/base_$(date +%Y%m%d) \
    -Ft -z -P --checkpoint=fast

# -Ft: tar 格式
# -z: gzip 压缩
# -P: 显示进度
# --checkpoint=fast: 快速检查点，减少备份时间

# ---- 第三步：模拟业务操作 ----
psql -d ecommerce -c "INSERT INTO orders (user_id, order_no, total_amount) VALUES (1, 'ORD20260617001', 999.00);"

# 记录当前时间（用于 PITR 恢复目标）
psql -c "SELECT now();"
# 假设输出：2026-06-17 10:30:00

# ---- 第四步：模拟误操作 ----
psql -d ecommerce -c "DELETE FROM orders WHERE order_no = 'ORD20260617001';"

# ---- 第五步：PITR 恢复 ----

# 1. 停止数据库
pg_ctl stop -D /var/lib/postgresql/data

# 2. 清空数据目录（保留 WAL 归档）
rm -rf /var/lib/postgresql/data/*

# 3. 恢复基础备份
tar -xzf /backup/base_20260617/base.tar.gz -C /var/lib/postgresql/data/

# 4. 配置恢复目标时间（恢复到误操作之前）
cat > /var/lib/postgresql/data/recovery.signal << EOF
restore_command = 'cp /backup/wal_archive/%f %p'
recovery_target_time = '2026-06-17 10:30:00'
recovery_target_action = 'promote'
EOF

# 5. 启动数据库，自动执行恢复
pg_ctl start -D /var/lib/postgresql/data

# 6. 验证数据已恢复
psql -d ecommerce -c "SELECT * FROM orders WHERE order_no = 'ORD20260617001';"
```

---

**Q4 解答：日常巡检 SQL**

```sql
-- ============================================================
-- 日常巡检 SQL 集合
-- ============================================================

-- 1. 检查连接数
SELECT state, count(*) AS conn_count
FROM pg_stat_activity
GROUP BY state
ORDER BY conn_count DESC;

-- 当前连接数 vs 最大连接数
SELECT count(*) AS current_connections,
       (SELECT setting::int FROM pg_settings WHERE name = 'max_connections') AS max_connections,
       round(count(*)::numeric / (SELECT setting::int FROM pg_settings WHERE name = 'max_connections') * 100, 1) AS usage_pct
FROM pg_stat_activity;

-- 2. 检查表空间使用
SELECT schemaname, tablename,
       pg_size_pretty(pg_total_relation_size(schemaname||'.'||tablename)) AS total_size,
       pg_size_pretty(pg_relation_size(schemaname||'.'||tablename)) AS table_size,
       pg_size_pretty(pg_total_relation_size(schemaname||'.'||tablename) - pg_relation_size(schemaname||'.'||tablename)) AS index_size
FROM pg_tables
WHERE schemaname = 'public'
ORDER BY pg_total_relation_size(schemaname||'.'||tablename) DESC
LIMIT 20;

-- 3. 检查慢查询（需要开启 pg_stat_statements 扩展）
CREATE EXTENSION IF NOT EXISTS pg_stat_statements;

SELECT query, calls, total_exec_time, mean_exec_time,
       rows, shared_blks_hit, shared_blks_read
FROM pg_stat_statements
ORDER BY mean_exec_time DESC
LIMIT 20;

-- 4. 检查失效索引（未使用的索引）
SELECT schemaname, tablename, indexname, idx_scan,
       pg_size_pretty(pg_relation_size(indexrelid)) AS index_size
FROM pg_stat_user_indexes
WHERE idx_scan = 0
  AND indexname NOT LIKE '%_pkey'
  AND indexname NOT LIKE '%_unique%'
ORDER BY pg_relation_size(indexrelid) DESC;

-- 5. 额外巡检：锁等待
SELECT blocked.pid AS blocked_pid,
       blocked.query AS blocked_query,
       blocking.pid AS blocking_pid,
       blocking.query AS blocking_query,
       blocked.wait_event_type,
       blocked.wait_event
FROM pg_stat_activity blocked
JOIN pg_locks blocked_locks ON blocked.pid = blocked_locks.pid
JOIN pg_locks blocking_locks ON blocked_locks.locktype = blocking_locks.locktype
    AND blocked_locks.database IS NOT DISTINCT FROM blocking_locks.database
    AND blocked_locks.relation IS NOT DISTINCT FROM blocking_locks.relation
    AND blocked_locks.page IS NOT DISTINCT FROM blocking_locks.page
    AND blocked_locks.tuple IS NOT DISTINCT FROM blocking_locks.tuple
    AND blocked_locks.pid != blocking_locks.pid
JOIN pg_stat_activity blocking ON blocking_locks.pid = blocking.pid
WHERE NOT blocked_locks.granted;
```

---

**Q5 解答：字段级权限控制**

```sql
-- ============================================================
-- 字段级权限控制：限制用户只能访问指定字段
-- PostgreSQL 不支持直接 GRANT 某些列，需通过视图实现
-- ============================================================

-- 场景：限制 readonly_user 只能访问 users 表的 id、email、created_at
-- 不能访问 api_key 等敏感字段

-- 方案一：创建列级视图
CREATE VIEW v_users_public AS
SELECT id, email, created_at
FROM users;

-- 授予视图查询权限
GRANT SELECT ON v_users_public TO readonly_user;

-- 撤销原表的 SELECT 权限
REVOKE SELECT ON users FROM readonly_user;

-- 验证：readonly_user 查询视图正常
-- SELECT * FROM v_users_public;  -- 成功
-- SELECT api_key FROM users;     -- 报错：权限不足

-- 方案二：使用列级 GRANT（PostgreSQL 原生支持）
-- 直接授予特定列的 SELECT 权限
REVOKE SELECT ON users FROM readonly_user;

GRANT SELECT (id, email, created_at) ON users TO readonly_user;

-- 验证
-- SELECT id, email FROM users;           -- 成功
-- SELECT id, email, api_key FROM users;  -- 报错：api_key 无权限

-- 方案三：行安全策略（Row Level Security，更细粒度）
-- 场景：用户只能看到自己的数据
ALTER TABLE users ENABLE ROW LEVEL SECURITY;

CREATE POLICY users_self_access ON users
    FOR ALL
    TO readwrite_user
    USING (id = current_user_id());  -- 需自定义函数获取当前用户 ID

-- 查看已有策略
SELECT * FROM pg_policies WHERE tablename = 'users';
```

---

**Q6 解答：数据库备份策略**

```
============================================================
数据库备份策略设计
============================================================

| 备份类型 | 频率       | 方式              | 保留时长 | 存储位置        |
|---------|-----------|-------------------|---------|----------------|
| 全量备份 | 每天凌晨2点 | pg_dump -Fc      | 30 天   | 本地 + OSS/S3  |
| 基础备份 | 每周日     | pg_basebackup    | 90 天   | 异地机房        |
| WAL归档 | 实时       | archive_command  | 90 天   | 本地 + OSS/S3  |
| 逻辑备份 | 每月1号    | pg_dump -Fp      | 365 天  | 冷存储          |

自动化备份脚本示例：
```

```bash
#!/bin/bash
# ============================================================
# 自动化备份脚本 backup_ecommerce.sh
# 配合 crontab 使用：0 2 * * * /opt/scripts/backup_ecommerce.sh
# ============================================================

BACKUP_DIR="/backup/ecommerce"
DATE=$(date +%Y%m%d_%H%M%S)
KEEP_DAYS=30
DB_NAME="ecommerce"
PG_USER="postgres"

# 创建备份目录
mkdir -p ${BACKUP_DIR}

# 1. 全量逻辑备份（自定义格式）
pg_dump -U ${PG_USER} -Fc ${DB_NAME} \
    -f ${BACKUP_DIR}/${DB_NAME}_${DATE}.dump

# 2. 压缩备份文件（进一步节省空间）
gzip ${BACKUP_DIR}/${DB_NAME}_${DATE}.dump

# 3. 上传到对象存储（可选）
# aws s3 cp ${BACKUP_DIR}/${DB_NAME}_${DATE}.dump.gz s3://db-backup/

# 4. 清理过期备份
find ${BACKUP_DIR} -name "*.dump.gz" -mtime +${KEEP_DAYS} -delete

# 5. 记录备份日志
echo "${DATE} - Backup completed: ${DB_NAME}_${DATE}.dump.gz" \
    >> ${BACKUP_DIR}/backup.log

# 6. 验证备份完整性
pg_restore --list ${BACKUP_DIR}/${DB_NAME}_${DATE}.dump.gz > /dev/null 2>&1
if [ $? -eq 0 ]; then
    echo "${DATE} - Backup verification: PASSED" >> ${BACKUP_DIR}/backup.log
else
    echo "${DATE} - Backup verification: FAILED" >> ${BACKUP_DIR}/backup.log
    # 发送告警
    # curl -X POST "https://hooks.slack.com/xxx" -d '{"text":"DB backup FAILED!"}'
fi
```

---

**Q7 解答：模拟误删数据恢复**

```bash
# ============================================================
# 模拟误删数据 + PITR 恢复到误删前 1 分钟
# ============================================================

# ---- 前提：已配置 WAL 归档，有基础备份 ----

# 1. 记录当前时间（误删前）
psql -U postgres -d ecommerce -c "SELECT now();"
# 输出：2026-06-17 14:30:00

# 2. 模拟误删操作
psql -U postgres -d ecommerce -c "DELETE FROM orders WHERE order_status = 1;"
# 误删了所有待支付订单！

# 3. 发现误删，立即记录时间
psql -U postgres -d ecommerce -c "SELECT now();"
# 输出：2026-06-17 14:31:00

# 4. 停止数据库
pg_ctl stop -D /var/lib/postgresql/data -m fast

# 5. 备份当前数据目录（以防恢复失败）
mv /var/lib/postgresql/data /var/lib/postgresql/data_corrupted

# 6. 恢复基础备份
tar -xzf /backup/base_20260615/base.tar.gz -C /var/lib/postgresql/data_new

# 7. 配置恢复目标（恢复到误删前 1 分钟）
cat > /var/lib/postgresql/data_new/recovery.signal << EOF
restore_command = 'cp /backup/wal_archive/%f %p'
recovery_target_time = '2026-06-17 14:29:00'
recovery_target_action = 'promote'
EOF

# 8. 启动数据库执行恢复
pg_ctl start -D /var/lib/postgresql/data_new

# 9. 验证数据已恢复
psql -U postgres -d ecommerce -c "SELECT count(*) FROM orders WHERE order_status = 1;"

# 10. 确认无误后，切换数据目录
pg_ctl stop -D /var/lib/postgresql/data_new
mv /var/lib/postgresql/data_new /var/lib/postgresql/data
pg_ctl start -D /var/lib/postgresql/data
```

---

**Q8 解答：PostgreSQL 小版本升级**

```bash
# ============================================================
# PostgreSQL 小版本升级（如 16.2 → 16.4）
# 小版本升级无需 pg_dump/pg_restore，直接替换二进制即可
# ============================================================

# ---- 升级步骤 ----

# 1. 查看当前版本
psql -c "SELECT version();"

# 2. 备份配置文件
cp /var/lib/postgresql/data/postgresql.conf /backup/postgresql.conf.bak
cp /var/lib/postgresql/data/pg_hba.conf /backup/pg_hba.conf.bak

# 3. 全量备份（升级前必须做）
pg_dumpall -U postgres -f /backup/pg_dumpall_before_upgrade.sql

# 4. 停止数据库
pg_ctl stop -D /var/lib/postgresql/data -m fast

# 5. 安装新版本（以 yum 为例）
yum install postgresql16-server-16.4

# 6. 启动数据库
pg_ctl start -D /var/lib/postgresql/data

# 7. 验证版本
psql -c "SELECT version();"

# 8. 执行例行维护
psql -c "REINDEX DATABASE ecommerce;"
psql -c "ANALYZE;"

# ---- 回滚方案 ----

# 如果升级后出现问题：
# 1. 停止数据库
pg_ctl stop -D /var/lib/postgresql/data

# 2. 降级安装旧版本
yum downgrade postgresql16-server-16.2

# 3. 恢复配置文件
cp /backup/postgresql.conf.bak /var/lib/postgresql/data/postgresql.conf
cp /backup/pg_hba.conf.bak /var/lib/postgresql/data/pg_hba.conf

# 4. 启动数据库
pg_ctl start -D /var/lib/postgresql/data

# 5. 如果数据损坏，从备份恢复
# dropdb ecommerce
# createdb ecommerce
# psql -d ecommerce -f /backup/pg_dumpall_before_upgrade.sql
```

---

**Q9 解答：调整数据库核心参数**

```ini
# ============================================================
# postgresql.conf 核心参数调优
# 假设服务器：16C 64G 内存，SSD 磁盘
# ============================================================

# ---- 连接数 ----
# 默认 100，根据业务并发量调整
# 公式：max_connections = 应用最大并发数 × 1.5（留余量）
# 注意：每个连接约占 5-10MB 内存
max_connections = 200

# ---- 共享内存 ----
# shared_buffers：缓存数据块，建议设为物理内存的 25%
# 公式：shared_buffers = 物理内存 × 25%
# 64G 内存 → 16G
shared_buffers = 16GB

# ---- 工作内存 ----
# work_mem：每个排序/哈希操作可用内存
# 公式：work_mem = (物理内存 - shared_buffers) / (max_connections × 3)
# 过大：并发高时内存不足；过小：排序落盘性能差
# 64G 内存，200 连接 → (64-16)GB / 600 ≈ 80MB
work_mem = 64MB

# ---- 维护工作内存 ----
# maintenance_work_mem：VACUUM、CREATE INDEX 等维护操作可用内存
# 建议设为物理内存的 5%-10%
maintenance_work_mem = 2GB

# ---- WAL 相关 ----
# wal_buffers：WAL 缓冲区，默认 -1（自动计算）
# 建议设为 shared_buffers 的 1/32，但不超过 64MB
wal_buffers = 64MB

# checkpoint_completion_target：检查点完成目标，0.9 表示在下一个检查点前 90% 的时间完成
checkpoint_completion_target = 0.9

# max_wal_size：WAL 最大大小，控制检查点频率
# 过小：检查点频繁，IO 压力大；过大：恢复时间长
max_wal_size = 4GB
min_wal_size = 1GB

# ---- 查询规划 ----
# effective_cache_size：规划器假设的可用缓存大小
# 不实际分配内存，仅影响查询计划选择
# 建议设为物理内存的 75%
effective_cache_size = 48GB

# random_page_cost：随机 IO 代价
# SSD 设为 1.1（接近顺序 IO），HDD 保持默认 4.0
random_page_cost = 1.1

# ---- 自动清理 ----
# autovacuum：必须开启
autovacuum = on
autovacuum_max_workers = 4          -- CPU 核数 / 4，但不少于 2
autovacuum_naptime = 30s            -- 检查间隔，默认 1min
autovacuum_vacuum_scale_factor = 0.05   -- 5% 行变更触发 VACUUM
autovacuum_analyze_scale_factor = 0.02  -- 2% 行变更触发 ANALYZE

# ---- 日志 ----
log_min_duration_statement = 1000   -- 记录超过 1 秒的慢查询
log_checkpoints = on
log_connections = on
log_disconnections = on
log_lock_waits = on
log_temp_files = 0

# 修改后重载配置（部分参数需重启）
# SELECT pg_reload_conf();  -- 不重启生效
# pg_ctl restart -D /var/lib/postgresql/data  -- 需重启生效
```

---

**Q10 解答：数据库日常运维手册**

```
============================================================
数据库日常运维手册
============================================================

一、每日巡检（工作日早上 9:00 执行）
------------------------------------------------------------

1. 检查数据库是否正常运行
   psql -c "SELECT pg_is_in_recovery();"

2. 检查连接数
   psql -c "SELECT count(*), state FROM pg_stat_activity GROUP BY state;"

3. 检查慢查询（前日 TOP10）
   psql -c "SELECT query, calls, mean_exec_time FROM pg_stat_statements
            ORDER BY mean_exec_time DESC LIMIT 10;"

4. 检查锁等待
   psql -c "SELECT pid, wait_event_type, wait_event, query
            FROM pg_stat_activity WHERE wait_event IS NOT NULL;"

5. 检查复制延迟（从库执行）
   psql -c "SELECT now() - pg_last_xact_replay_timestamp() AS replication_lag;"

6. 检查磁盘空间
   psql -c "SELECT pg_size_pretty(pg_database_size('ecommerce')) AS db_size;"
   df -h /var/lib/postgresql/data

7. 检查备份是否成功
   ls -la /backup/ecommerce/ | tail -5

二、每周巡检（周日上午执行）
------------------------------------------------------------

1. 检查表膨胀率
   SELECT schemaname, tablename,
          pg_size_pretty(pg_total_relation_size(schemaname||'.'||tablename)) AS size,
          n_dead_tup, n_live_tup,
          round(n_dead_tup::numeric / NULLIF(n_live_tup, 0) * 100, 2) AS bloat_pct
   FROM pg_stat_user_tables
   ORDER BY n_dead_tup DESC LIMIT 20;

2. 检查失效索引
   SELECT indexname, idx_scan, pg_size_pretty(pg_relation_size(indexrelid))
   FROM pg_stat_user_indexes WHERE idx_scan = 0
   AND indexname NOT LIKE '%_pkey';

3. 检查未使用的表
   SELECT relname, n_live_tup, last_vacuum, last_autovacuum, last_analyze
   FROM pg_stat_user_tables WHERE n_live_tup > 0
   ORDER BY last_autovacuum NULLS FIRST LIMIT 10;

4. 手动 VACUUM 膨胀严重的表
   VACUUM ANALYZE orders;
   VACUUM ANALYZE order_items;

5. 检查 WAL 归档状态
   SELECT * FROM pg_stat_archiver;

6. 审查权限变更
   SELECT * FROM pg_roles WHERE rolname LIKE '%user%';

三、每月巡检（每月1号执行）
------------------------------------------------------------

1. 全量备份验证（恢复到测试库，验证数据完整性）
   pg_restore -d ecommerce_test /backup/latest.dump
   psql -d ecommerce_test -c "SELECT count(*) FROM orders;"

2. 索引健康度分析
   SELECT indexname, idx_scan, idx_tup_read, idx_tup_fetch,
          pg_size_pretty(pg_relation_size(indexrelid))
   FROM pg_stat_user_indexes
   ORDER BY pg_relation_size(indexrelid) DESC;

3. 表统计信息更新
   ANALYZE VERBOSE;

4. 容量趋势分析
   SELECT date_trunc('month', now()) AS month,
          pg_size_pretty(pg_database_size('ecommerce')) AS current_size;
   -- 对比上月数据，计算增长率

5. 安全审计
   -- 检查异常登录
   SELECT usename, application_name, client_addr, state
   FROM pg_stat_activity
   WHERE usename NOT IN ('postgres', 'readonly_user', 'readwrite_user');

6. 参数配置审查
   SELECT name, setting, unit, source
   FROM pg_settings
   WHERE source != 'default' AND source != 'override'
   ORDER BY name;
```

---

### L11 参考答案（Q8）

**Q8 解答：支持 99.99% 可用性的数据库架构方案**

99.99% 可用性 = 全年停机不超过 52.6 分钟，需要消除所有单点故障，实现自动故障切换。

```
============================================================
99.99% 可用性数据库架构图
============================================================

                        ┌─────────────┐
                        │  DNS / VIP  │  ← 域名切换或 VIP 漂移
                        └──────┬──────┘
                               │
                    ┌──────────┴──────────┐
                    │                     │
              ┌─────┴─────┐         ┌─────┴─────┐
              │ HAProxy   │         │ HAProxy   │  ← 负载均衡（双节点）
              │ (主)      │         │ (备)      │
              └─────┬─────┘         └─────┬─────┘
                    │                     │
         ┌──────────┴─────────────────────┴──────────┐
         │                                            │
   ┌─────┴─────┐                              ┌─────┴─────┐
   │ PgBouncer │                              │ PgBouncer │  ← 连接池（2节点）
   │ (写端口)   │                              │ (读端口)   │
   └─────┬─────┘                              └─────┬─────┘
         │                                            │
    ┌────┴────┐                              ┌───────┴───────┐
    │         │                              │               │
┌───┴───┐ ┌───┴───┐                   ┌─────┴────┐   ┌─────┴────┐
│ PG主  │ │ PG主  │                   │ PG从1    │   │ PG从2    │
│(机房A)│ │(机房B)│                   │(机房A)   │   │(机房B)   │
│Patroni│ │Patroni│                   │Patroni   │   │Patroni   │
└───┬───┘ └───┬───┘                   └──────────┘   └──────────┘
    │         │                              ▲               ▲
    │  同步复制 │                              │               │
    └────┬────┘                              │               │
         │                    ┌──────────────┘               │
         │                    │ 异步复制                      │
         └────────────────────┴──────────────────────────────┘
```

**各组件作用与配置要点：**

```yaml
# ============================================================
# 1. Patroni 集群管理（自动故障切换，RTO < 30s）
# ============================================================
# patroni.yml 示例（主节点A）
scope: ecommerce-cluster
name: pg-node-a
restapi:
  listen: 0.0.0.0:8008
  connect_address: 10.0.1.10:8008

etcd:
  hosts: 10.0.1.100:2379,10.0.1.101:2379,10.0.1.102:2379

bootstrap:
  dcs:
    ttl: 30
    loop_wait: 10
    maximum_lag_on_failover: 1048576  # 1MB，延迟超过此值不切换
    postgresql:
      use_pg_rewind: true
      parameters:
        wal_level: replica
        hot_standby: "on"
        max_wal_senders: 10
        synchronous_commit: on
        synchronous_standby_names: "pg-node-b"  # 同步从库

postgresql:
  listen: 0.0.0.0:5432
  data_dir: /var/lib/postgresql/data
  authentication:
    superuser:
      username: postgres
      password: SuperSecret
    replication:
      username: replicator
      password: ReplSecret
```

```bash
# ============================================================
# 2. HAProxy 负载均衡（健康检查 + 读写分离路由）
# ============================================================
# /etc/haproxy/haproxy.cfg

global
    maxconn 10000

defaults
    mode tcp
    timeout connect 5s
    timeout client 30m
    timeout server 30m

# 写入端口：只路由到主库
listen pg_write
    bind *:5000
    option httpchk GET /primary
    http-check expect status 200
    default-server inter 3s fall 3 rise 2 on-marked-down shutdown-sessions
    server pg-a 10.0.1.10:5432 maxconn 200 check port 8008
    server pg-b 10.0.1.11:5432 maxconn 200 check port 8008 backup

# 读取端口：路由到所有从库（轮询）
listen pg_read
    bind *:5001
    balance roundrobin
    option httpchk GET /replica
    http-check expect status 200
    default-server inter 3s fall 3 rise 2 on-marked-down shutdown-sessions
    server pg-replica-a 10.0.1.12:5432 maxconn 300 check port 8008
    server pg-replica-b 10.0.1.13:5432 maxconn 300 check port 8008
```

```ini
# ============================================================
# 3. PgBouncer 连接池（减少连接开销，防止连接风暴）
# ============================================================
# /etc/pgbouncer/pgbouncer.ini

[databases]
ecommerce = host=10.0.1.10 port=5432 dbname=ecommerce

[pgbouncer]
listen_addr = 0.0.0.0
listen_port = 6432
auth_type = md5
auth_file = /etc/pgbouncer/userlist.txt
pool_mode = transaction      ; 事务级连接池，最大化复用
max_client_conn = 1000       ; 最大客户端连接
default_pool_size = 50       ; 每个数据库/用户对的默认池大小
reserve_pool_size = 10       ; 预留池大小
reserve_pool_timeout = 3     ; 等待预留连接的超时时间
server_idle_timeout = 300    ; 空闲服务端连接超时
```

```
============================================================
4. 跨机房部署策略
============================================================

组件          | 机房A          | 机房B          | 说明
-------------|---------------|---------------|------------------
PG 主库       | 10.0.1.10     | 10.0.1.11     | Patroni 自动切换
PG 从库       | 10.0.1.12     | 10.0.1.13     | 读负载分担
Patroni       | 各节点内置      | 各节点内置      | 集群管理
etcd 集群     | 10.0.1.100    | 10.0.1.101-102| 奇数节点，分布式一致性
HAProxy       | 10.0.1.200    | 10.0.1.201    | Keepalived VIP 漂移
PgBouncer     | 10.0.1.210    | 10.0.1.211    | 连接池
WAL 归档存储   | OSS/S3        | OSS/S3        | 跨区域复制

============================================================
5. 可用性计算
============================================================

- 主库故障：Patroni 自动切换，RTO ≈ 15-30s
- 从库故障：HAProxy 自动摘除，读请求无影响
- 机房级故障：DNS/VIP 切换到备用机房，RTO ≈ 1-3min
- 年度计划停机：每月1次滚动升级，每次 < 5min（主从切换）

理论可用性 = (365×24×60 - 30s×2 - 5min×12) / (365×24×60) ≈ 99.998%
```

```sql
-- ============================================================
-- 6. 监控告警配置（配合 Prometheus + Grafana）
-- ============================================================

-- 关键监控指标
-- 1. 主库存活：pg_up == 1
-- 2. 复制延迟：pg_replication_lag_seconds < 5
-- 3. 连接数使用率：pg_stat_activity_count / max_connections < 80%
-- 4. 事务提交率：pg_stat_database_xact_commit / (commit + rollback) > 99%
-- 5. 缓存命中率：pg_stat_database_blks_hit / (hit + read) > 99%
-- 6. 死锁频率：pg_stat_database_deadlocks == 0
-- 7. VACUUM 积压：pg_stat_user_tables.n_dead_tup / n_live_tup < 10%

-- 告警规则示例（Prometheus AlertManager）
-- - P0：主库宕机 > 30s → 电话告警
-- - P1：复制延迟 > 30s → 短信告警
-- - P2：连接数 > 80% → 飞书/钉钉告警
-- - P3：慢查询 > 5s → 邮件告警
```

---

### L12 参考答案（Q1-Q9）

**Q1 解答：定位并优化 CPU 占用 100% 的慢 SQL**

```sql
-- ============================================================
-- 完整排查与优化过程
-- ============================================================

-- ---- 第一步：定位 CPU 占用高的进程 ----
-- 在操作系统层面
-- top -c  → 找到 CPU 占用最高的 postgres 进程 PID

-- ---- 第二步：定位对应的 SQL ----
SELECT pid, datname, usename, state, query, query_start,
       now() - query_start AS duration
FROM pg_stat_activity
WHERE pid = 12345;  -- 替换为实际 PID

-- 或查看所有活跃查询，按执行时间排序
SELECT pid, query, now() - query_start AS duration, state
FROM pg_stat_activity
WHERE state = 'active'
ORDER BY duration DESC;

-- ---- 第三步：分析执行计划 ----
-- 假设找到问题 SQL：
-- SELECT * FROM orders WHERE order_no LIKE '%202606%';
EXPLAIN ANALYZE
SELECT * FROM orders WHERE order_no LIKE '%202606%';

-- 输出可能显示：
-- Seq Scan on orders (cost=0.00..15420.00 rows=100 width=200) (actual time=0.5..120.3 rows=50 loops=1)
-- Filter: (order_no ~~ '%202606%'::text)
-- Rows Removed by Filter: 1000000
-- Planning Time: 0.1 ms
-- Execution Time: 120.5 ms

-- 问题：LIKE '%xxx%' 导致全表扫描（Seq Scan），无法走索引

-- ---- 第四步：优化方案 ----

-- 方案1：如果只需要前缀匹配，改为 LIKE '202606%'
-- 这样可以走 B-tree 索引
SELECT * FROM orders WHERE order_no LIKE '202606%';

-- 方案2：如果需要任意位置匹配，使用 pg_trgm 扩展
CREATE EXTENSION pg_trgm;
CREATE INDEX idx_orders_order_no_trgm ON orders USING gin (order_no gin_trgm_ops);

-- 再次查看执行计划
EXPLAIN ANALYZE
SELECT * FROM orders WHERE order_no LIKE '%202606%';
-- 预期：Bitmap Index Scan on idx_orders_order_no_trgm

-- 方案3：如果查询模式固定，使用表达式索引
CREATE INDEX idx_orders_order_no_suffix ON orders (right(order_no, 8));

-- ---- 第五步：验证优化效果 ----
-- 优化前：Execution Time: 120.5 ms
-- 优化后：Execution Time: 0.8 ms
-- 性能提升：150 倍

-- ---- 第六步：应急处理（如果 SQL 正在执行且无法优化） ----
-- 取消正在执行的查询
SELECT pg_cancel_backend(12345);  -- 温和取消

-- 如果无法取消，强制终止连接
SELECT pg_terminate_backend(12345);  -- 强制终止
```

---

**Q2 解答：排查数据库 IO 过高**

```sql
-- ============================================================
-- IO 过高排查全链路方案
-- ============================================================

-- ---- 第一步：确认 IO 现象 ----
-- 操作系统层面
-- iostat -x 1 10  → 查看 %util、await、svctm
-- iotop -o        → 查看哪个进程 IO 最高

-- ---- 第二步：定位 IO 来源 ----

-- 1. 检查是否有大量顺序扫描
SELECT relname, idx_scan, seq_scan,
       seq_scan + idx_scan AS total_scan,
       round(seq_scan::numeric / NULLIF(seq_scan + idx_scan, 0) * 100, 2) AS seq_pct
FROM pg_stat_user_tables
ORDER BY seq_scan DESC
LIMIT 20;

-- 2. 检查缓冲区命中率
SELECT sum(blks_hit) AS hit, sum(blks_read) AS read,
       round(sum(blks_hit)::numeric / NULLIF(sum(blks_hit) + sum(blks_read), 0) * 100, 2) AS hit_ratio
FROM pg_stat_database;

-- 命中率 < 99% 说明 shared_buffers 不足或查询未走索引

-- 3. 检查 checkpoint 频率
SELECT * FROM pg_stat_bgwriter;
-- checkpoints_timed 少，checkpoints_req 多 → 检查点太频繁，增加 max_wal_size

-- 4. 检查 VACUUM 活动
SELECT relname, n_dead_tup, last_vacuum, last_autovacuum
FROM pg_stat_user_tables
WHERE n_dead_tup > 10000
ORDER BY n_dead_tup DESC;

-- ---- 第三步：SQL 层优化 ----

-- 1. 为高 seq_scan 的表添加索引
-- CREATE INDEX idx_xxx ON table_name(column);

-- 2. 优化大查询，减少扫描行数
-- 使用覆盖索引避免回表
-- CREATE INDEX idx_cover ON orders(user_id, id) INCLUDE (order_no, total_amount);

-- ---- 第四步：配置层优化 ----

-- 1. 增加 shared_buffers（减少磁盘读）
-- shared_buffers = 物理内存 × 25%

-- 2. 增加 effective_cache_size（影响查询计划）
-- effective_cache_size = 物理内存 × 75%

-- 3. 调整检查点参数（减少磁盘写尖峰）
-- max_wal_size = 4GB
-- checkpoint_completion_target = 0.9

-- 4. 调整 bgwriter（后台写）
-- bgwriter_delay = 200ms
-- bgwriter_lru_maxpages = 1000

-- ---- 第五步：硬件层优化 ----

-- 1. 确认磁盘类型：HDD → SSD（随机 IO 提升 10-100 倍）
-- 2. 确认 RAID 策略：RAID10（读写均衡）> RAID5（写惩罚）
-- 3. 确认 IOPS 是否达到瓶颈：云盘考虑升级到更高 IOPS 规格
-- 4. 考虑 WAL 和数据分盘：减少 IO 争抢
--   - 数据盘：/var/lib/postgresql/data
--   - WAL 盘：symlink pg_wal 到独立 SSD
```

---

**Q3 解答：连接数打满故障处理**

```sql
-- ============================================================
-- 连接数打满：应急处理 + 长期根治
-- ============================================================

-- ---- 应急处理（5 分钟内恢复） ----

-- 1. 确认连接数已打满
SELECT count(*) AS current_conn,
       (SELECT setting::int FROM pg_settings WHERE name = 'max_connections') AS max_conn
FROM pg_stat_activity;

-- 2. 找出占用连接最多的用户/应用
SELECT usename, application_name, client_addr, count(*) AS conn_count
FROM pg_stat_activity
GROUP BY usename, application_name, client_addr
ORDER BY conn_count DESC;

-- 3. 找出空闲连接（最可能的问题来源）
SELECT pid, usename, application_name, state, query,
       now() - state_change AS idle_duration
FROM pg_stat_activity
WHERE state = 'idle'
ORDER BY state_change;

-- 4. 批量清理长时间空闲连接（空闲超过 30 分钟）
SELECT pg_terminate_backend(pid)
FROM pg_stat_activity
WHERE state = 'idle'
  AND now() - state_change > interval '30 minutes'
  AND pid != pg_backend_pid();

-- 5. 如果仍无法连接，通过单用户模式操作
-- pg_ctl stop -D /var/lib/postgresql/data -m immediate
-- 修改 postgresql.conf: max_connections = 500
-- pg_ctl start -D /var/lib/postgresql/data

-- ---- 长期根治方案 ----

-- 1. 部署 PgBouncer 连接池
-- 将 max_connections 从 200 降到 100，PgBouncer 管理连接复用
-- pool_mode = transaction  → 事务级复用，100 个后端连接可支撑 1000+ 客户端

-- 2. 配置连接超时
-- postgresql.conf:
-- idle_in_transaction_session_timeout = 600000  -- 10分钟空闲事务超时
-- tcp_keepalives_idle = 60
-- tcp_keepalives_interval = 10
-- tcp_keepalives_count = 10

-- 3. 应用层优化
-- - 使用连接池（HikariCP / Druid）
-- - 设置最大连接数 = CPU 核数 × 2 + 磁盘数
-- - 设置连接超时和空闲回收

-- 4. 监控告警
-- 连接数 > 80% 时告警
SELECT count(*)::numeric / (SELECT setting::int FROM pg_settings WHERE name = 'max_connections') * 100 AS usage_pct
FROM pg_stat_activity;
```

---

**Q4 解答：慢查询日志与监控告警**

```ini
# ============================================================
# 慢查询日志配置
# ============================================================

# postgresql.conf

# 1. 开启慢查询日志
log_min_duration_statement = 1000    # 记录超过 1 秒的查询

# 2. 日志格式优化
log_line_prefix = '%t [%p] %u@%d '   # 时间 [PID] 用户@数据库
log_statement = 'none'                # 不记录所有 SQL（避免日志膨胀）

# 3. pg_stat_statements 扩展
shared_preload_libraries = 'pg_stat_statements'
pg_stat_statements.max = 10000
pg_stat_statements.track = all
```

```sql
-- 创建扩展
CREATE EXTENSION IF NOT EXISTS pg_stat_statements;

-- 查询 TOP 20 慢查询
SELECT query, calls, total_exec_time, mean_exec_time,
       max_exec_time, rows, shared_blks_hit, shared_blks_read
FROM pg_stat_statements
ORDER BY total_exec_time DESC
LIMIT 20;

-- 重置统计（定期清理）
SELECT pg_stat_statements_reset();
```

```yaml
# ============================================================
# Prometheus + Grafana 监控告警
# ============================================================

# postgres_exporter 部署
# docker run -d --name postgres_exporter \
#   -e DATA_SOURCE_NAME="postgresql://postgres:xxx@10.0.1.10:5432/ecommerce?sslmode=disable" \
#   -p 9187:9187 prometheuscommunity/postgres-exporter

# Prometheus 告警规则
groups:
  - name: postgresql
    rules:
      - alert: SlowQueryDetected
        expr: pg_stat_statements_mean_exec_time_seconds > 5
        for: 1m
        labels:
          severity: warning
        annotations:
          summary: "慢查询检测: {{ $labels.query }}"
          description: "平均执行时间 {{ $value }}s"

      - alert: LongRunningQuery
        expr: pg_stat_activity_max_tx_duration_seconds > 300
        for: 2m
        labels:
          severity: critical
        annotations:
          summary: "长事务检测: 超过 5 分钟"

      - alert: HighConnectionUsage
        expr: pg_stat_activity_count / pg_settings_max_connections > 0.8
        for: 5m
        labels:
          severity: warning
        annotations:
          summary: "连接数使用率超过 80%"
```

---

**Q5 解答：数据库容量规划**

```
============================================================
未来 1 年数据库容量规划
============================================================

一、当前基线数据
------------------------------------------------------------
指标          | 当前值          | 采集时间
-------------|----------------|----------
数据量        | 5000 万行       | 2026-06
数据库大小    | 80 GB          | 2026-06
日均增量      | 50 万行         | 近 30 天均值
日均 SQL      | 200 万次        | 近 30 天均值
QPS 峰值      | 500/s          | 大促期间
磁盘使用率    | 40% (200GB/500GB)| 2026-06
内存使用率    | 60% (38G/64G)  | 2026-06
CPU 使用率    | 35% (峰值 70%) | 2026-06

二、增长预测
------------------------------------------------------------
假设：业务年增长 100%（电商行业常见增速）

指标          | 6 个月后        | 12 个月后
-------------|----------------|----------
数据量        | 1.4 亿行        | 2.3 亿行
数据库大小    | 224 GB         | 368 GB
日均增量      | 100 万行        | 200 万行
QPS 峰值      | 1000/s         | 2000/s

三、资源规划
------------------------------------------------------------

1. 磁盘规划
   - 当前：500GB，使用率 40%
   - 12 个月后：数据 368GB + WAL 50GB + 索引 100GB + 预留 30% = ~720GB
   - 建议：升级到 1TB SSD，或启动分库分表
   - 分水岭：数据量超过 500GB 建议启动分库分表评估

2. 内存规划
   - 当前：64GB，shared_buffers=16GB
   - 12 个月后：shared_buffers 需 32GB，总内存需 128GB
   - 建议：提前升级到 128GB 内存

3. CPU 规划
   - 当前：16C，峰值 70%
   - 12 个月后：QPS 翻倍，CPU 峰值将超 100%
   - 建议：升级到 32C，或读写分离分担读负载

4. 关键时间节点
   - T+3月：数据量达 1 亿，启动分库分表评估
   - T+6月：内存升级到 128GB
   - T+9月：部署读写分离，从库分担 60% 读请求
   - T+12月：完成分库分表，支撑 2 亿+ 数据量
```

---

**Q6 解答：死锁频发排查与根治**

```sql
-- ============================================================
-- 死锁频发排查方案
-- ============================================================

-- ---- 第一步：查看最近死锁信息 ----
SELECT pid, blocked_pid, blocked_query, blocking_query,
       locktype, relation::regclass, mode, granted
FROM pg_locks l
JOIN pg_stat_activity a ON l.pid = a.pid
WHERE NOT l.granted
ORDER BY l.pid;

-- ---- 第二步：分析死锁日志 ----
-- postgresql.conf 配置：
-- log_lock_waits = on
-- deadlock_timeout = 1s

-- 查看日志中的死锁信息
-- grep "deadlock detected" /var/log/postgresql/postgresql-*.log

-- 典型死锁场景：
-- 事务A：先锁 orders(id=1) → 等待 order_items(order_id=1)
-- 事务B：先锁 order_items(order_id=1) → 等待 orders(id=1)

-- ---- 第三步：定位死锁根因 ----

-- 1. 检查是否有更新顺序不一致
-- 事务A：UPDATE orders SET ... WHERE id=1; UPDATE order_items SET ... WHERE order_id=1;
-- 事务B：UPDATE order_items SET ... WHERE order_id=1; UPDATE orders SET ... WHERE id=1;
-- 根因：两个事务以不同顺序访问相同资源

-- 2. 检查是否有长事务持有锁
SELECT pid, now() - xact_start AS duration, query, state
FROM pg_stat_activity
WHERE xact_start IS NOT NULL
ORDER BY duration DESC;

-- ---- 第四步：根治方案 ----

-- 方案1：统一资源访问顺序（最根本）
-- 所有事务都按 id 从小到大的顺序获取锁
-- 应用层保证：先操作 orders，再操作 order_items

-- 方案2：缩短事务范围
-- 将大事务拆分为小事务，减少锁持有时间
-- 错误：BEGIN; → 操作10张表 → COMMIT;  (锁持有时间长)
-- 正确：BEGIN; → 操作1张表 → COMMIT;   (锁持有时间短)

-- 方案3：降低隔离级别
-- 如果业务允许，从 SERIALIZABLE 降到 READ COMMITTED
SET TRANSACTION ISOLATION LEVEL READ COMMITTED;

-- 方案4：添加显式锁排序
-- 使用 SELECT FOR UPDATE 显式加锁，保证顺序
BEGIN;
SELECT * FROM orders WHERE id = 1 FOR UPDATE;      -- 先锁主表
SELECT * FROM order_items WHERE order_id = 1 FOR UPDATE;  -- 再锁明细表
UPDATE orders SET total_amount = 999 WHERE id = 1;
UPDATE order_items SET quantity = 2 WHERE order_id = 1;
COMMIT;

-- 方案5：设置锁等待超时（避免无限等待）
SET lock_timeout = '5s';  -- 等待锁超过 5 秒自动失败
```

---

**Q7 解答：VACUUM 与 AUTOVACUUM 优化**

```sql
-- ============================================================
-- 表膨胀问题排查与 VACUUM 优化
-- ============================================================

-- ---- 第一步：检查表膨胀情况 ----

-- 使用 pgstattuple 扩展精确检测
CREATE EXTENSION pgstattuple;

SELECT schemaname, tablename,
       pg_size_pretty(pg_total_relation_size(schemaname||'.'||tablename)) AS total_size,
       round(dead_tuple_percent, 2) AS dead_pct,
       dead_tuple_count,
       free_space
FROM pgstattuple('orders');

-- 粗略估算膨胀率
SELECT schemaname, tablename,
       n_live_tup, n_dead_tup,
       round(n_dead_tup::numeric / NULLIF(n_live_tup + n_dead_tup, 0) * 100, 2) AS bloat_pct,
       last_vacuum, last_autovacuum, last_analyze
FROM pg_stat_user_tables
ORDER BY n_dead_tup DESC;

-- ---- 第二步：分析 AUTOVACUUM 为何未生效 ----

-- 1. 检查 autovacuum 是否开启
SELECT name, setting FROM pg_settings WHERE name LIKE 'autovacuum%';

-- 2. 检查是否有长事务阻止 VACUUM
-- 长事务会阻止清理其快照之后的死元组
SELECT pid, now() - xact_start AS duration, query
FROM pg_stat_activity
WHERE xact_start IS NOT NULL
  AND now() - xact_start > interval '1 hour'
ORDER BY duration DESC;

-- 3. 检查是否有未消费的复制槽
SELECT slot_name, active, restart_lsn,
       pg_current_wal_lsn() - restart_lsn AS retained_wal
FROM pg_replication_slots;

-- ---- 第三步：优化 AUTOVACUUM 配置 ----

-- 全局配置（postgresql.conf）
autovacuum = on
autovacuum_max_workers = 4              -- 增加工作进程
autovacuum_naptime = 30s                -- 缩短检查间隔
autovacuum_vacuum_scale_factor = 0.05   -- 5% 行变更触发
autovacuum_analyze_scale_factor = 0.02  -- 2% 行变更触发 ANALYZE
autovacuum_vacuum_cost_delay = 10ms     -- 降低 IO 影响
autovacuum_vacuum_cost_limit = 1000     -- 提高每次清理量

-- 针对大表单独配置（更激进的清理策略）
ALTER TABLE orders SET (
    autovacuum_vacuum_scale_factor = 0.01,   -- 1% 即触发
    autovacuum_analyze_scale_factor = 0.005,  -- 0.5% 触发 ANALYZE
    autovacuum_vacuum_cost_limit = 2000       -- 提高清理速度
);

-- ---- 第四步：紧急处理严重膨胀 ----

-- 1. 手动 VACUUM（不锁表，但可能无法回收所有空间）
VACUUM ANALYZE orders;

-- 2. VACUUM FULL（锁表，完全回收空间，重建表）
-- 注意：会锁表，在业务低峰执行
VACUUM FULL ANALYZE orders;

-- 3. 使用 pg_repack 扩展（在线重建，不锁表）
CREATE EXTENSION pg_repack;
-- pg_repack table orders;

-- 4. 验证膨胀是否消除
SELECT pg_size_pretty(pg_total_relation_size('orders')) AS size_after;
```

---

**Q8 解答：数据库监控体系设计**

```
============================================================
数据库监控体系：性能 + 可用性 + 容量 三大维度
============================================================

一、性能维度
------------------------------------------------------------
指标                    | 告警阈值          | 采集频率
------------------------|------------------|----------
QPS                     | > 80% 峰值容量    | 10s
平均查询响应时间         | > 500ms          | 10s
P99 查询响应时间         | > 3s             | 10s
慢查询数量（>1s）       | > 10/min         | 1min
缓存命中率              | < 99%            | 30s
锁等待数量              | > 5              | 10s
死锁次数                | > 0              | 1min
事务回滚率              | > 1%             | 1min
复制延迟                | > 5s             | 10s

二、可用性维度
------------------------------------------------------------
指标                    | 告警阈值          | 采集频率
------------------------|------------------|----------
数据库存活              | pg_up == 0       | 10s
主库角色                | 非 primary       | 10s
连接数使用率            | > 80%            | 30s
连接数使用率            | > 95% (P0)       | 10s
WAL 归档失败            | failed_count > 0 | 1min
备份状态                | 最近24h无备份     | 1h
Patroni 集群健康        | 成员数 < 预期     | 10s
PgBouncer 连接池使用率  | > 90%            | 30s

三、容量维度
------------------------------------------------------------
指标                    | 告警阈值          | 采集频率
------------------------|------------------|----------
磁盘使用率              | > 80%            | 5min
磁盘使用率              | > 90% (P1)       | 1min
表空间使用率            | > 80%            | 5min
数据增长率              | 偏离预测 > 50%   | 1d
WAL 积压量              | > 10GB           | 5min
最大表 TOP10            | 单表 > 100GB     | 1h
连接数趋势              | 周环比增长 > 20% | 1d
```

```sql
-- ============================================================
-- 监控数据采集 SQL（配合 postgres_exporter）
-- ============================================================

-- 性能指标
SELECT datname, xact_commit, xact_rollback,
       blks_hit, blks_read,
       tup_returned, tup_fetched,
       deadlocks
FROM pg_stat_database;

-- 可用性指标
SELECT pg_is_in_recovery();
SELECT count(*) FROM pg_stat_activity;
SELECT * FROM pg_stat_archiver;

-- 容量指标
SELECT pg_database_size('ecommerce');
SELECT tablename, pg_size_pretty(pg_total_relation_size(schemaname||'.'||tablename))
FROM pg_tables WHERE schemaname = 'public'
ORDER BY pg_total_relation_size(schemaname||'.'||tablename) DESC;

-- 复制指标
SELECT client_addr, state, sent_lsn, replay_lsn,
       sent_lsn - replay_lsn AS replication_lag_bytes
FROM pg_stat_replication;
```

---

**Q9 解答：综合故障演练 — 数据库响应突然变慢**

```
============================================================
综合故障演练：数据库响应突然变慢
完整排查思路：现象 → 假设 → 验证 → 定位 → 解决 → 复盘
============================================================

一、故障现象
------------------------------------------------------------
- 应用报接口超时，P99 从 200ms 飙升到 5s
- 数据库 CPU 从 30% 飙升到 95%
- 连接数从 50 激增到 180（接近 max_connections=200）

二、排查步骤
------------------------------------------------------------

Step 1：确认数据库层面是否有异常（1 分钟内）
```

```sql
-- 1.1 检查连接数和状态
SELECT state, count(*), now() - xact_start AS max_duration
FROM pg_stat_activity
GROUP BY state
ORDER BY count(*) DESC;

-- 1.2 检查是否有锁等待
SELECT blocked.pid, blocked.query AS blocked_query,
       blocking.pid, blocking.query AS blocking_query
FROM pg_stat_activity blocked
JOIN pg_locks blocked_locks ON blocked.pid = blocked_locks.pid
JOIN pg_locks blocking_locks ON blocked_locks.locktype = blocking_locks.locktype
    AND blocked_locks.database IS NOT DISTINCT FROM blocking_locks.database
    AND blocked_locks.relation IS NOT DISTINCT FROM blocking_locks.relation
    AND blocked_locks.pid != blocking_locks.pid
JOIN pg_stat_activity blocking ON blocking_locks.pid = blocking.pid
WHERE NOT blocked_locks.granted;

-- 1.3 检查当前执行的 SQL
SELECT pid, query, now() - query_start AS duration, wait_event_type, wait_event
FROM pg_stat_activity
WHERE state = 'active'
ORDER BY duration DESC;
```

```
Step 2：定位根因（假设发现以下情况）
------------------------------------------------------------

发现1：大量连接处于 'active' 状态，执行同一条 SQL
发现2：该 SQL 是：SELECT * FROM orders WHERE user_id = 1001 ORDER BY created_at DESC;
发现3：该 SQL 执行计划显示 Seq Scan（全表扫描）
发现4：pg_stat_user_tables 显示 orders 表 idx_scan=0

Step 3：验证假设
------------------------------------------------------------
```

```sql
-- 3.1 查看执行计划
EXPLAIN ANALYZE
SELECT * FROM orders WHERE user_id = 1001 ORDER BY created_at DESC;

-- 输出：Seq Scan on orders (cost=0.00..25000.00 rows=50 width=200)
-- 原因：idx_orders_user_id 索引失效或被误删

-- 3.2 检查索引是否存在
SELECT indexname, indexdef FROM pg_indexes WHERE tablename = 'orders';

-- 发现：idx_orders_user_id 不存在！可能是某次 DDL 操作误删
```

```
Step 4：紧急修复
------------------------------------------------------------
```

```sql
-- 4.1 立即重建索引（CONCURRENTLY 不锁表）
CREATE INDEX CONCURRENTLY idx_orders_user_id ON orders(user_id);

-- 4.2 优化排序，创建覆盖索引
CREATE INDEX CONCURRENTLY idx_orders_uid_created
    ON orders(user_id, created_at DESC)
    INCLUDE (order_no, total_amount, order_status);

-- 4.3 验证执行计划
EXPLAIN ANALYZE
SELECT * FROM orders WHERE user_id = 1001 ORDER BY created_at DESC;
-- 预期：Index Scan using idx_orders_uid_created

-- 4.4 清理积压的查询连接
SELECT pg_terminate_backend(pid)
FROM pg_stat_activity
WHERE query LIKE '%SELECT * FROM orders WHERE user_id%'
  AND now() - query_start > interval '30 seconds'
  AND pid != pg_backend_pid();
```

```
Step 5：验证恢复
------------------------------------------------------------
- CPU 从 95% 降到 35%
- 连接数从 180 降到 50
- P99 从 5s 降到 200ms
- 应用接口恢复正常

三、复盘与优化
------------------------------------------------------------

1. 根因：索引被误删，导致全表扫描，大量查询积压

2. 预防措施：
   - 开启 DDL 审计日志
     log_statement = 'ddl'
   - 索引变更走变更流程，禁止直接操作生产库
   - 部署索引监控：每小时检查关键索引是否存在
```

```sql
-- 索引监控脚本
SELECT tablename, indexname
FROM pg_indexes
WHERE tablename IN ('orders', 'order_items', 'users', 'users_info')
  AND indexname IN ('idx_orders_user_id', 'idx_orders_status',
                     'idx_order_items_order', 'idx_order_items_product')
ORDER BY tablename, indexname;
-- 如果结果行数 < 4，触发告警
```

```
3. 应急流程优化：
   - 建立索引故障 SOP：发现 → 确认 → CONCURRENTLY 重建 → 验证
   - 配置自动告警：seq_scan 异常增长时自动通知
   - 定期备份索引定义，便于快速恢复

4. 知识沉淀：
   - 记录到故障库：故障时间、现象、根因、修复步骤、预防措施
   - 更新巡检手册：增加索引存在性检查项
```

---

## 五、每周日历排期

### 阶段一：入门级（L1-L3，第 1-4 周）

| 周 | 级别 | 周一-周三 | 周四-周五 | 周六 | 周日 |
|---|------|----------|----------|------|------|
| W1 | L1 | 单表 SELECT/WHERE/ORDER BY | 聚合函数/GROUP BY/LIMIT | 综合练习 Q1-Q10 | 错题复盘 + 补充练习 |
| W2 | L2 | JOIN 关联查询 | GROUP BY 聚合 + 子查询 | 综合练习 Q1-Q8 | 阶段复习：L1+L2 联合查询 |
| W3 | L3 | 三表 JOIN + 多维度统计 | 子查询 + 综合查询 | 综合练习 Q1-Q10 | 错题复盘 |
| W4 | 复习 | L1-L3 全部重做错题 | 模拟验收测试 | 阶段验收 | 通过后进入阶段二 |

### 阶段二：精通级（L4-L6，第 5-12 周）

| 周 | 级别 | 周一-周三 | 周四-周五 | 周六 | 周日 |
|---|------|----------|----------|------|------|
| W5 | L4 | 窗口函数 ROW_NUMBER/RANK/LAG | 窗口函数 SUM/LEAD + CTE | 练习 Q1-Q5 | 复盘 + 补充练习 |
| W6 | L4 | 复杂子查询 + 综合统计 | 练习 Q6-Q9 | 错题复盘 | L4 验收 |
| W7 | L5 | 三大范式分析 + 约束设计 | 事务 ACID + BEGIN/COMMIT/ROLLBACK | 练习 Q1-Q4 | 复盘 |
| W8 | L5 | 索引设计 + 购物车表设计 | 练习 Q5-Q8 | 错题复盘 | L5 验收 |
| W9 | L6 | 视图 + 物化视图 | 存储过程 + 函数 | 练习 Q1-Q4 | 复盘 |
| W10 | L6 | 触发器设计 | 练习 Q5-Q8 | 综合项目 Q9 设计 | 综合项目 Q9 实现 |
| W11 | 复习 | L4-L6 全部重做错题 | 模拟验收测试 | 阶段验收 | 通过后进入阶段三 |
| W12 | 缓冲 | 补充弱项 | 综合项目优化 | 自由练习 | 阶段三准备 |

### 阶段三：Master 级（L7-L9，第 13-24 周）

| 周 | 级别 | 周一-周三 | 周四-周五 | 周六 | 周日 |
|---|------|----------|----------|------|------|
| W13 | L7 | EXPLAIN ANALYZE 解读 + 索引原理 | 联合索引 + 最左前缀 | 练习 Q1-Q4 | 复盘 |
| W14 | L7 | 模糊查询优化 + 索引失效场景 | 覆盖索引 + 冗余索引清理 | 练习 Q5-Q8 | 复盘 |
| W15 | L7 | 百万级数据测试 + 索引规范 | 练习 Q9-Q10 | L7 验收 | 错题复盘 |
| W16 | 缓冲 | L7 补充弱项 | 综合索引优化实战 | 自由练习 | L8 准备 |
| W17 | L8 | 事务隔离级别 + MVCC 原理 | 悲观锁 + 乐观锁 | 练习 Q1-Q4 | 复盘 |
| W18 | L8 | 行锁/表锁/死锁分析 | 秒杀场景设计 | 练习 Q5-Q8 | L8 验收 |
| W19 | 缓冲 | L8 补充弱项 | 并发场景综合实战 | 自由练习 | L9 准备 |
| W20 | L9 | 表分区 + 水平分表设计 | 垂直分库 + 数据归档 | 练习 Q1-Q4 | 复盘 |
| W21 | L9 | 读写分离 + 日志表分表 | 跨库问题 + 分布式事务 | 练习 Q5-Q8 | 复盘 |
| W22 | L9 | 千万级架构综合设计 | 练习 Q9 | L9 验收 | 错题复盘 |
| W23 | 复习 | L7-L9 全部重做错题 | 模拟验收测试 | 阶段验收 | 通过后进入阶段四 |
| W24 | 缓冲 | 补充弱项 | 架构设计综合复盘 | 自由练习 | 阶段四准备 |

### 阶段四：DBA 级（L10-L12，第 25-48 周）

| 周 | 级别 | 周一-周三 | 周四-周五 | 周六 | 周日 |
|---|------|----------|----------|------|------|
| W25 | L10 | 用户权限管理 + pg_dump 备份 | PITR 增量备份 | 练习 Q1-Q3 | 复盘 |
| W26 | L10 | 巡检 SQL + 字段级权限 | 练习 Q4-Q5 | 复盘 | 补充练习 |
| W27 | L10 | 备份策略设计 + 误删恢复演练 | 版本升级 + 参数调优 | 练习 Q6-Q9 | 复盘 |
| W28 | L10 | 运维手册编写 | 练习 Q10 | L10 验收 | 错题复盘 |
| W29-32 | 缓冲 | L10 实操巩固 | 模拟运维场景 | 自由练习 | L11 准备 |
| W33 | L11 | 流复制集群搭建 | 主从数据同步验证 | 练习 Q1 | 复盘 |
| W34 | L11 | Patroni 自动切换配置 | 模拟主库宕机切换 | 练习 Q2 | 复盘 |
| W35 | L11 | 一主多从 + 读写分离 | 主从延迟优化 | 练习 Q3-Q4 | 复盘 |
| W36 | L11 | 双主架构设计 | 磁盘损坏故障演练 | 练习 Q5-Q6 | 复盘 |
| W37 | L11 | PgBouncer 连接池部署 | 99.99% 可用性架构设计 | 练习 Q7-Q8 | L11 验收 |
| W38-40 | 缓冲 | L11 实操巩固 | 高可用综合演练 | 自由练习 | L12 准备 |
| W41 | L12 | 慢 SQL 排查优化 | IO 过高全链路优化 | 练习 Q1-Q2 | 复盘 |
| W42 | L12 | 连接数打满故障处理 | 慢查询监控告警配置 | 练习 Q3-Q4 | 复盘 |
| W43 | L12 | 容量规划 + 死锁排查 | VACUUM 优化 + 表膨胀处理 | 练习 Q5-Q7 | 复盘 |
| W44 | L12 | 监控体系设计 | 综合故障演练 | 练习 Q8-Q9 | L12 验收 |
| W45-47 | 复习 | L10-L12 全部重做错题 | 模拟 DBA 面试 | 综合故障演练 | 阶段验收 |
| W48 | 结业 | 全路径回顾 | 能力评估 | 结业总结 | 持续学习 |

---

## 六、阶段间衔接说明

### 阶段一 → 阶段二（L3 → L4）

**衔接要点**：
- L1-L3 掌握了基础 CRUD 和多表关联，L4 开始进入高级查询
- **关键跨越**：从"会写 SQL"到"写好 SQL"，窗口函数是核心分水岭
- **衔接练习**：用 L3 的用户消费报表（Q10）引入窗口函数，对比 GROUP BY 和窗口函数的差异
- **验收门槛**：L3 所有练习正确率 90% 以上，能独立完成三表关联查询

**过渡建议**：
1. 复习 L3 的 GROUP BY 和子查询，理解其局限性（无法做排名、累计、环比）
2. 先理解窗口函数的概念（OVER、PARTITION BY、ORDER BY），再动手写
3. 用 L3 的数据做对比：同一需求分别用 GROUP BY 和窗口函数实现

### 阶段二 → 阶段三（L6 → L7）

**衔接要点**：
- L4-L6 掌握了高级查询和数据库编程，L7 开始进入性能优化
- **关键跨越**：从"功能实现"到"性能优化"，需要理解数据库内部原理
- **衔接练习**：用 L6 的存储过程和触发器引入执行计划分析，理解代码背后的执行逻辑
- **验收门槛**：L6 综合项目（Q9）独立完成，能设计完整的下单流程

**过渡建议**：
1. 先学习 EXPLAIN 输出格式，理解 Seq Scan、Index Scan、Bitmap Scan 的区别
2. 用 L4-L6 的查询做性能基线，记录每条查询的执行时间
3. 生成百万级测试数据，体验数据量对查询性能的影响

### 阶段三 → 阶段四（L9 → L10）

**衔接要点**：
- L7-L9 掌握了性能优化和架构设计，L10 开始进入 DBA 运维
- **关键跨越**：从"开发视角"到"运维视角"，关注点从 SQL 性能转向系统稳定性
- **衔接练习**：用 L9 的分库分表架构引入备份恢复需求，理解架构设计必须考虑运维
- **验收门槛**：L9 千万级架构方案（Q9）设计合理，能解释每个设计决策

**过渡建议**：
1. 搭建独立的 PostgreSQL 实例，模拟生产环境
2. 先掌握备份恢复（DBA 的底线能力），再学习权限管理和日常巡检
3. 将 L7-L9 的优化经验融入日常巡检，形成"优化 → 监控 → 巡检"的闭环

---

## 七、学习资源推荐

### 官方文档（必读）

| 资源 | 说明 | 适用阶段 |
|------|------|---------|
| [PostgreSQL 官方文档](https://www.postgresql.org/docs/current/) | 最权威的参考，遇到问题首选 | 全阶段 |
| [EXPLAIN 输出格式](https://www.postgresql.org/docs/current/using-explain.html) | 理解执行计划的必备参考 | L7+ |
| [MVCC 机制](https://www.postgresql.org/docs/current/mvcc.html) | 事务与并发控制的核心原理 | L8+ |
| [分区表](https://www.postgresql.org/docs/current/ddl-partitioning.html) | 表分区设计参考 | L9+ |
| [高可用与复制](https://www.postgresql.org/docs/current/high-availability.html) | 主从复制与故障切换 | L11+ |

### 推荐书籍

| 书名 | 作者 | 适用阶段 | 说明 |
|------|------|---------|------|
| 《PostgreSQL 指南：内幕探索》 | 青木峰郎等 | L4-L9 | 深入理解 PostgreSQL 内部原理 |
| 《PostgreSQL 即学即用》 | Regina Obe 等 | L1-L6 | 实战导向，适合入门到精通 |
| 《数据库索引设计与优化》 | Tapio Lahdenmaki | L7-L8 | 索引设计的经典著作 |
| 《高性能 PostgreSQL》 | 赵振平 | L7-L12 | 国内作者，贴合国内运维场景 |
| 《Designing Data-Intensive Applications》 | Martin Kleppmann | L9+ | 分布式数据系统设计圣经 |
| 《PostgreSQL 14 内幕》 | Egor Rogov | L10-L12 | 深入源码级别理解 |

### 在线资源

| 资源 | 说明 | 适用阶段 |
|------|------|---------|
| [PostgreSQL Wiki](https://wiki.postgresql.org/) | 社区知识库，包含大量最佳实践 | 全阶段 |
| [pgMustard](https://www.pgmustard.com/) | EXPLAIN 分析可视化工具 | L7+ |
| [Depesz EXPLAIN](https://explain.depesz.com/) | 在线执行计划分析 | L7+ |
| [Patroni 文档](https://patroni.readthedocs.io/) | 高可用集群管理 | L11+ |
| [PgBouncer 文档](https://www.pgbouncer.org/) | 连接池配置参考 | L11+ |
| [pg_partman](https://github.com/pgpartman/pg_partman) | 自动分区管理扩展 | L9+ |
| [postgres_exporter](https://github.com/prometheus-community/postgres_exporter) | Prometheus 监控采集 | L12+ |

### 实践环境

| 工具 | 说明 | 适用阶段 |
|------|------|---------|
| Docker PostgreSQL | 快速搭建练习环境 | L1-L6 |
| Vagrant + 多 VM | 模拟多节点集群 | L7-L12 |
| pgbench | 内置基准测试工具 | L7+ |
| pg_stat_statements | SQL 性能统计 | L7+ |
| pg_repack | 在线表重建（替代 VACUUM FULL） | L12 |
| pg_trgm | 模糊查询优化扩展 | L7+ |
| postgres_fdw | 跨库联邦查询 | L9+ |

### 社区与交流

| 渠道 | 说明 |
|------|------|
| [PostgreSQL 中文社区](http://www.postgres.cn/) | 国内最大的 PG 社区 |
| [PostgreSQL Slack](https://postgresteam.slack.com/) | 国际社区实时交流 |
| [Stack Overflow postgresql 标签](https://stackoverflow.com/questions/tagged/postgresql) | 问答社区 |
| [PostgreSQL Weekly](https://postgresweekly.com/) | 每周资讯邮件 |
| [PGCon](https://www.pgcon.org/) | 年度开发者大会 |

> （注：部分内容可能由 AI 生成）
