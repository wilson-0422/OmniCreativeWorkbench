
# 创作工作台

一个面向创意团队的协作工作台，支持写作、设计、视频、音频等多类型项目的管理与协作。

## 适用场景

- 创意团队项目管理
- 设计稿协作与评审
- 内容创作流程管理
- 多媒体资产管理

## 核心功能

1. **项目管理**
   - 多类型项目创建（写作/设计/视频/音频）
   - 项目状态流转（草稿/进行中/评审/已发布）
   - 项目详情与进度追踪

2. **资产管理**
   - 项目文件上传与管理
   - 文件类型自动识别
   - 存储路径管理

3. **评论协作**
   - 项目评论与讨论
   - 评论回复功能
   - 评审反馈

4. **标签系统**
   - 项目标签分类
   - 标签筛选浏览

## 技术栈

- **语言**: Rust
- **框架**: Actix-web
- **数据库**: SQLite (rusqlite)
- **模板引擎**: Tera
- **认证**: Session + bcrypt

## 目录结构

```
src/
├── main.rs              # 服务入口
├── config/              # 配置与数据库
├── models/              # 数据模型
├── handlers/            # 请求处理器
├── services/            # 业务服务层
├── middleware/          # 中间件
├── routes/              # 路由配置
└── seed/                # 种子数据
templates/               # 页面模板
static/                  # 静态资源
```

## Docker 启动方式

```bash
docker build -t pub-creative-studio .
docker run -p 8080:8080 pub-creative-studio
```

## 本地启动方式

```bash
cargo build --release
./target/release/creative-studio
```

## 默认账号

- 用户名: admin / 邮箱: admin@example.com / 密码: admin123
- 用户名: creator1 / 邮箱: creator@example.com / 密码: creator123
- 用户名: reviewer1 / 邮箱: reviewer@example.com / 密码: reviewer123

## 可扩展方向

1. 实时协作编辑功能
2. 文件版本控制
3. 在线预览支持
4. 工作流自动化
5. 团队权限精细控制
6. Webhook 通知集成
