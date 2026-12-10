# TickerBar

在 macOS 菜单栏显示股票价格、涨跌和持仓收益的本地工具。没有常驻主窗口，也不显示 Dock 图标。

行情来自腾讯免费接口，无需注册、无需密钥、不登录券商账户。

<img src="docs/images/menubar.png" alt="菜单栏显示当前价、涨跌幅与持仓收益（示意）" width="180">

就是菜单栏上这一小条。显示哪些数据、什么格式，都可以自己定。

> 图片基于 [0.2.2 公开测试版](https://github.com/Daytimestill/ticker-bar/releases/tag/v0.2.2-beta)，股票、行情及持仓均为演示数据。菜单栏与下拉为示意图，实际外观随 macOS 主题而变。

## 功能

### 点开看全部持仓

<img src="docs/images/dropdown.png" alt="菜单栏下拉列表展示当前股票与多币种合计（示意）" width="400">

最多 8 只股票，一次请求批量刷新（固定 3 秒），点任意行即可切换菜单栏显示哪只。

**多币种按币种分开合计，绝不相加**——没有汇率数据源，港币与人民币混加只会得出看似精确的错误数字。

### 菜单栏放不下？用快捷键速览

<img src="docs/images/quick-view.png" alt="实时速览显示分币种的总持仓收益、股票现价和涨跌，右上角可进入设置" width="380">

默认按 `⌃⌘T`（Control + Command + T）打开速览，再按一次或按 Esc 收起；也可以在「设置 → 系统」换绑快捷键。

### 到价提醒

<img src="docs/images/notification.png" alt="试发价格提醒后，TickerBar 设置窗口内出现的提示" width="360">

价格、涨跌幅、持仓收益到达阈值时发系统通知。采用**穿越触发**——回落后再次越过才响，不会在阈值附近反复轰炸。上图是设置窗口内收到提醒时的提示，后台则由 macOS 显示通知。

通知文案可完全自定义（比如换成「今天吃了三斤肉」），也可以设为静默。休市期间用「试发」就能验证通知链路，不必等开盘。

<img src="docs/images/settings-alerts.png" alt="提醒规则设置页" width="760">

### 菜单栏显示什么，自己定

<img src="docs/images/settings-display.png" alt="菜单栏显示项配置页，含实时预览" width="760">

18 种数据项任意勾选与排序，包含单股收益、总持仓收益及对应收益率；精度、正负号、万/亿缩写逐项可调。已选项可直接暂停或删除，暂停时保留排序与格式配置，改动即时反映在顶部预览里。

总持仓只有一种币种时直接显示 `总盈+1.2万`；存在多种币种时才分别标记，例如 `HKD总盈+1.2万/CNY总盈-800`。任一持仓行情尚未更新时会显示“总盈待更新”，不会把残缺结果当成完整合计。

按交易时段与行情时间戳区分 交易中 / 休市 / 延迟（A 股与港股分别判定）。

### 股票与持仓

<img src="docs/images/settings-stock.png" alt="股票列表管理页" width="760">

搜索添加，拖动排序，列表顺序即菜单栏下拉的顺序。每只股票可单独填写持仓数量与成本，收益全部在本地算。

## 安装

> ⚠️ **本应用未经 Apple 公证（notarization）**，从网上下载后 macOS 会拦截。这是所有未付费加入 Apple 开发者计划的开源 macOS 应用的共同处境，不是软件有问题。

1. 从 [Releases](https://github.com/Daytimestill/ticker-bar/releases) 下载 `TickerBar.dmg`，把 TickerBar 拖入「应用程序」
2. 首次打开会提示无法验证开发者，此时**不要**反复双击，按以下任一方式放行：

   **方式一（图形界面）**：打开 系统设置 → 隐私与安全性，滚动到底部会看到「已阻止 TickerBar」，点「仍要打开」并输入密码。只需做一次。

   **方式二（命令行）**：
   ```bash
   xattr -dr com.apple.quarantine /Applications/TickerBar.app
   ```

3. 首次启动会自动打开设置窗并显示引导：搜索添加股票、按需配置持仓与提醒

**不放心可执行文件的话，直接从源码构建**（见下方「开发」），自己编出来的包不带 quarantine 标记，不会被拦。

要求 macOS 13 及以上，Apple Silicon 与 Intel 均支持。

## 数据与隐私

这是一个纯本地工具，**没有账号体系、没有服务端、没有遥测、没有崩溃上报、没有第三方 SDK**。

**留在本机的数据**——股票列表、持仓数量与成本、提醒规则、显示偏好，明文 JSON 存放于：

```
~/Library/Application Support/com.neza.tickerbar/config.json
```

文件权限为 `0600`（仅当前系统用户可读写）。持仓数据不加密，仅靠文件系统权限保护——对单用户本机小工具是合理取舍，但请知悉。

每次保存前会把上一版配置保留为同目录下的 `config.json.bak`。如果误开了较旧版本的 TickerBar，而配置来自较新版本，旧程序会拒绝写入并保留原文件，不再把它误判为损坏配置后重置。

**会发出去的请求**——只有两类，都发往腾讯公开行情接口：

| 用途 | 地址 | 携带内容 |
|------|------|----------|
| 拉取行情 | `https://qt.gtimg.cn/q=...` | 股票代码 |
| 搜索股票 | `https://smartbox.gtimg.cn/s3/...` | 你输入的关键词 |

请求不带 Cookie、不带用户标识、不需要登录。User-Agent 只包含应用名与版本号，不含用户名或设备信息。**持仓数量与成本永远不会离开本机**——收益全部在本地计算。

短暂断网时，最近一次错误会保留在菜单栏提示中并自动重试；如果没有主动选择“市场状态”字段，菜单栏正文不会额外插入 `!` 或 `↻`。启用“市场状态”后则会用“断 / 连”等明确文字展示连接情况。

## 免责声明

行情来自腾讯免费公开接口，可能存在延迟、中断或错误，**仅供参考，不构成任何投资建议**。本工具不对数据准确性作任何担保，据此产生的任何投资决策与损失由使用者自行承担。

该接口为腾讯提供的公开服务，本项目仅作个人查询用途、未做任何规避或高频请求（固定 3 秒间隔、批量合并、失败指数退避）。接口的可用性与使用条款由腾讯决定，随时可能变化。

## 开发

```bash
pnpm install
pnpm tauri dev                # 开发模式
pnpm release                  # 构建 Universal 包（Apple Silicon + Intel）
```

构建产物在 `src-tauri/target/universal-apple-darwin/release/bundle/`。本地构建使用 ad-hoc 签名，仅供自用；对外分发需替换为 Apple Developer ID 签名并公证。

## 质量检查

```bash
pnpm test:coverage            # 前端测试 + 覆盖率
pnpm build                    # 类型检查 + 构建

cd src-tauri
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
cargo audit
```

## Windows 版？

目前只有 macOS 版。想做的话，[`docs/WINDOWS_PORT.md`](docs/WINDOWS_PORT.md) 讲清了难在哪、要做什么、有哪些坑。

结论先放这儿：**代码层面移植不难，难的是产品形态得重新设计。** 业务逻辑全是平台无关的，但 **Windows 系统托盘不支持显示文字**（`tray-icon` crate 标注 `Windows: Unsupported`），而「不打开任何窗口、扫一眼就知道现在多少钱」正是这个应用的立身之本。文档里给了三个方向和各自的代价。

## 技术栈

Tauri 2（Rust 后端 + Vue 3 前端），行情计算使用 `rust_decimal` 避免浮点误差。

## 许可

[MIT](LICENSE)
