> 🎯 **现实检验员** | 步骤 4/5 | 11.5s

---

我将作为 TestingRealityChecker 执行严格的现实检验验证。首先，我需要了解当前项目的测试环境和代码结构。

## 步骤 1：现实检查命令

```bash
# 1. 查看项目根目录结构
ls -la

# 2. 查找测试文件
find . -name "*.test.*" -o -name "*.spec.*" -o -name "*test*" -type f | head -50

# 3. 查找参考答案/答案文件
find . -name "*answer*" -o -name "*reference*" -o -name "*solution*" -o -name "*key*" | head -30

# 4. 查看关键配置文件
cat package.json 2>/dev/null || cat composer.json 2>/dev/null || echo "No standard config found"

# 5. 查看测试框架配置
cat jest.config.* 2>/dev/null || cat vitest.config.* 2>/dev/null || cat phpunit.xml 2>/dev/null || echo "No test framework config found"
```

让我先探索项目结构：

```bash
ls -la
```