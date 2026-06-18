#!/usr/bin/env bash
# ============================================================
# PostgreSQL 分级学习实战 — 一键启动与初始化脚本
# 用法:
#   ./setup.sh          启动容器并等待就绪
#   ./setup.sh reset    删除数据卷并重新初始化
#   ./setup.sh stop     停止容器
#   ./setup.sh status   查看容器与数据库状态
# ============================================================

set -euo pipefail

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[0;33m'
CYAN='\033[0;36m'
NC='\033[0m'

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
cd "$SCRIPT_DIR"

info()  { echo -e "${CYAN}[INFO]${NC}  $*"; }
ok()    { echo -e "${GREEN}[OK]${NC}    $*"; }
warn()  { echo -e "${YELLOW}[WARN]${NC}  $*"; }
fail()  { echo -e "${RED}[FAIL]${NC}  $*"; exit 1; }

# ----------------------------------------------------------
# 检查依赖
# ----------------------------------------------------------
check_deps() {
    local missing=()
    command -v docker &>/dev/null || missing+=("docker")
    if [[ ${#missing[@]} -gt 0 ]]; then
        fail "缺少必要命令: ${missing[*]}"
    fi

    if ! docker info &>/dev/null; then
        fail "Docker 守护进程未运行，请先启动 Docker"
    fi
}

# ----------------------------------------------------------
# 启动容器
# ----------------------------------------------------------
start() {
    check_deps

    info "启动 PostgreSQL 容器 ..."
    docker compose up -d

    info "等待数据库就绪 ..."
    local retries=30
    while (( retries > 0 )); do
        if docker compose exec -T postgres pg_isready -U postgres &>/dev/null; then
            ok "PostgreSQL 已就绪"
            break
        fi
        retries=$((retries - 1))
        sleep 1
    done

    if (( retries == 0 )); then
        fail "PostgreSQL 启动超时，请检查日志: docker compose logs"
    fi

    # 验证种子数据
    info "验证种子数据 ..."
    local result
    result=$(docker compose exec -T postgres psql -U postgres -t -A -c \
        "SELECT count(*) FROM users;" 2>/dev/null || echo "0")
    result=$(echo "$result" | tr -d '[:space:]')

    if [[ "$result" == "8" ]]; then
        ok "种子数据验证通过 (users: 8 条)"
    else
        warn "种子数据可能未加载 (users: ${result} 条)，尝试手动初始化 ..."
        docker compose exec -T postgres psql -U postgres -f /docker-entrypoint-initdb.d/01-init.sql
    fi

    echo ""
    ok "环境就绪! 连接信息:"
    echo -e "  主机:   ${CYAN}localhost${NC}"
    echo -e "  端口:   ${CYAN}5432${NC}"
    echo -e "  用户:   ${CYAN}postgres${NC}"
    echo -e "  密码:   ${CYAN}postgres${NC}"
    echo -e "  数据库: ${CYAN}postgres${NC}"
    echo ""
    echo -e "  ${YELLOW}psql 连接:${NC}  psql -h localhost -U postgres"
    echo -e "  ${YELLOW}Rust 程序:${NC}  cargo run -- --init"
}

# ----------------------------------------------------------
# 重置（删除数据卷 + 重新初始化）
# ----------------------------------------------------------
reset() {
    warn "将删除容器和数据卷，重新初始化 ..."
    read -rp "确认继续? [y/N] " confirm
    if [[ "$confirm" != "y" && "$confirm" != "Y" ]]; then
        info "已取消"
        return
    fi

    docker compose down -v
    info "数据卷已删除，重新启动 ..."
    start
}

# ----------------------------------------------------------
# 停止容器
# ----------------------------------------------------------
stop() {
    info "停止容器 ..."
    docker compose down
    ok "容器已停止"
}

# ----------------------------------------------------------
# 查看状态
# ----------------------------------------------------------
status() {
    check_deps

    echo ""
    info "容器状态:"
    docker compose ps
    echo ""

    if docker compose exec -T postgres pg_isready -U postgres &>/dev/null; then
        ok "PostgreSQL 运行中"
        echo ""
        info "数据概览:"
        docker compose exec -T postgres psql -U postgres -c \
            "SELECT 'users' AS 表, count(*) AS 行数 FROM users
             UNION ALL SELECT 'users_info', count(*) FROM users_info
             UNION ALL SELECT 'orders', count(*) FROM orders
             UNION ALL SELECT 'products', count(*) FROM products
             UNION ALL SELECT 'order_items', count(*) FROM order_items
             ORDER BY 表;"
    else
        warn "PostgreSQL 未运行"
    fi
    echo ""
}

# ----------------------------------------------------------
# 主入口
# ----------------------------------------------------------
case "${1:-}" in
    reset)  reset  ;;
    stop)   stop   ;;
    status) status ;;
    *)      start  ;;
esac
