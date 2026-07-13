# ✨ Any Clean (永和清理)

Any Clean 是一款基于 **Tauri 2 + Rust + Vue 3 + TypeScript** 构建的轻量级、超现代、智能化的系统垃圾清理与磁盘空间分析桌面工具。

它结合了 Rust 后端的高性能与安全性，以及 Vue 3 极简优雅的 Fluent（微软流畅设计）磨砂玻璃界面。更融入了 **DeepSeek AI** 技术，可一键批量对扫描出的文件进行安全风险评估，指导用户进行决策，避免误删重要系统文件。

---

## 🌟 核心特性

- 🧹 **常规清理**：极速检索系统临时目录、应用缓存、日志文件以及垃圾空文件夹。支持多维分类预览与一键按需清理。
- 🔍 **大文件扫描**：自定义大小阈值（如大于 100MB、1GB），深度递归锁定磁盘中的臃肿巨无霸文件，支持在资源管理器中一键定位或安全删除。
- 📊 **磁盘深度分析**：以分层可视化的目录树或大小排序形式展示磁盘目录占用空间，并提供精细化的文件风险级别评定。
- 🤖 **DeepSeek AI 智能风险评估**：
  - 基于文件路径、后缀、应用上下文，调用 AI 分析文件用途及删除后果。
  - 智能分类出“系统崩溃级”、“软件损坏级”、“谨慎处理”、“安全清理”四档风险，并给出专业清理建议。
  - 支持 **SQLite 本地数据库缓存**（基于 Rust 的 `rusqlite`），同路径分析结果秒级加载，避免重复消耗 API 额度。
- ⚙️ **开发与调试安全模式**：
  - **移入回收站模式**：采用 Rust `trash` 库底层调用，删除文件时将它们移入系统回收站而非直接粉碎，支持用户误删后一键恢复，特别适用于对未知软件缓存路径进行调试测试。
  - **直接永久删除模式**：传统底层擦除，释放空间更快捷。
  - 拥有完全配置的可视化系统设置页面，包含 AI API Key 及并发批处理尺寸自定义。
- 🎨 **超高级 UI/UX 设计**：
  - 支持**深浅双色模式**，一键顺畅切换。
  - 基于 Tailwind CSS 的 Fluent 亚克力磨砂玻璃质感、流动背景光效与微交互弹跳动画。
  - 支持“秒回”式过滤体验：清理完毕后，数据在前端内存级动态过滤并瞬间呈现更新结果，无需耗时重扫。

---

## 🛠️ 技术栈

| 模块 | 技术选型 | 说明 |
| :--- | :--- | :--- |
| **应用容器** | **Tauri v2** | 基于 Rust，比 Electron 体积减少 90%，内存占用极低。 |
| **后端语言** | **Rust 2021** | 提供极致的底层文件操作速度与内存安全保障。 |
| **前端框架** | **Vue 3 (Composition API)** | 现代化前端工程结构，全响应式组合式逻辑。 |
| **构建与开发** | **Vite + TypeScript** | 极速的热重载与强类型规范约束。 |
| **样式库** | **Tailwind CSS** | 精准实现高度定制的毛玻璃（Glassmorphism）与 Fluent 面板。 |
| **本地数据缓存**| **SQLite (rusqlite)** | 独立缓存 AI 对路径的分析报告，提升性能。 |
| **系统交互** | **rfd / trash** | 调用原生系统文件夹挑选器与操作系统回收站 API。 |

---

## 🚀 快速上手

### 1. 开发前准备

确保您的本地开发环境已经安装了：
- [Node.js](https://nodejs.org/) (建议 v18+)
- [Rust 及 Cargo 工具链](https://www.rust-lang.org/tools/install) (系统编译 Tauri 应用所需)

### 2. 安装依赖

进入项目根目录：
```bash
npm install
```

### 3. 运行开发服务器

启动 Tauri 桌面开发热重载客户端：
```bash
npm run tauri dev
```
此命令将自动编译 Rust 后端代码、启动 Vite 前端服务并唤起 Any Clean 桌面窗口。

### 4. 生产包打包

若想将项目打包为各平台的免安装可执行程序或安装包（Windows 下为 `.msi` 或 `.exe`）：
```bash
npm run tauri build
```
打包好的安装程序会输出在 `src-tauri/target/release/bundle/` 下。

---

## ⚙️ 配置说明

应用根目录下的 `config.json` 包含如下配置：
```json
{
  "deepseek_api_key": "您的sk-api-key",
  "deepseek_chunk_size": 30,
  "delete_to_recycle_bin": true
}
```
- `deepseek_api_key`: 您的 DeepSeek 开发者秘钥。如为空，将默认在分析时启用极速的本地 Mock 静态评估机制。
- `deepseek_chunk_size`: AI 批量扫描文件时单次拆分批大小，建议配置在 `10` 至 `100` 之间。
- `delete_to_recycle_bin`: 设置为 `true` 时，垃圾清理会将文件推入回收站，设置为 `false` 时为永久删除。

---

## 📂 项目结构

```text
├── config.json               # 配置文件 (API 秘钥、安全模式等)
├── src/                      # 前端 Vue 3 工程源码
│   ├── assets/               # 静态资源与全局样式
│   ├── components/           # 复用界面组件 (如 Sidebar 等)
│   ├── views/                # 业务视图页面 (Dashboard, Analyzer, Scanner, Settings)
│   ├── router/               # 路由定义 (Vue Router)
│   ├── main.ts               # Vue 应用入口
│   └── style.css             # Tailwind 全局层定义及 Fluent 微样式
├── src-tauri/                # 后端 Rust 工程源码
│   ├── Cargo.toml            # Rust 依赖项声明 (包括 tauri, trash, rusqlite)
│   ├── tauri.conf.json       # Tauri 打包及权限规则配置文件
│   └── src/
│       ├── main.rs           # 后端守护进程入口
│       ├── lib.rs            # 命令绑定控制中心 (清理行为判定、配置更新)
│       ├── scanner.rs        # 系统级目录遍历扫描核心模块
│       └── db.rs             # SQLite 本地数据缓存模块
```

---

## 📄 开源许可证

本项目基于 [MIT License](LICENSE) 许可协议开源，您可以自由修改、再分发或进行商业用途，但请保留原作者版权信息。

---

*Powered by Yonghe 🚀*
