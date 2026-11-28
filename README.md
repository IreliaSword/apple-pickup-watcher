<!-- markdownlint-disable MD033 MD041 -->
<div align="center">

<img src="assets/icon.png" alt="Apple Pickup Watcher 图标" width="112" height="112">

# Apple Pickup Watcher

**苹果直营店到店取货库存监控与到货提醒**

盯住你想买的 iPhone、iPad、Mac 或 Apple Watch，选定的 Apple Store 一有货就通知你。<br>
桌面应用、命令行 `apw` 和 agent skill 三种形态，免费开源。

<sub>Free, open-source Apple Store pickup stock monitor with restock alerts for macOS, Windows and Linux.</sub>

<br>

[![最新版本](https://img.shields.io/github/v/release/ENCHIGO/apple-pickup-watcher?label=release&color=2563eb)](https://github.com/ENCHIGO/apple-pickup-watcher/releases/latest)
[![下载量](https://img.shields.io/github/downloads/ENCHIGO/apple-pickup-watcher/total?label=downloads&color=16a34a)](https://github.com/ENCHIGO/apple-pickup-watcher/releases)
[![CI](https://img.shields.io/github/actions/workflow/status/ENCHIGO/apple-pickup-watcher/ci.yml?branch=main&event=push&label=CI)](https://github.com/ENCHIGO/apple-pickup-watcher/actions/workflows/ci.yml)
[![CLI](https://img.shields.io/github/actions/workflow/status/ENCHIGO/apple-pickup-watcher/cli.yml?branch=main&event=push&label=CLI)](https://github.com/ENCHIGO/apple-pickup-watcher/actions/workflows/cli.yml)
[![许可](https://img.shields.io/github/license/ENCHIGO/apple-pickup-watcher?color=6b7280)](LICENSE)
[![平台](https://img.shields.io/badge/platform-macOS%20%7C%20Windows%20%7C%20Linux-111827)](https://github.com/ENCHIGO/apple-pickup-watcher/releases/latest)

[项目主页](https://enchigo.github.io/apple-pickup-watcher/) · [English](README.en.md) · [下载桌面版](https://github.com/ENCHIGO/apple-pickup-watcher/releases/latest) · [CLI 文档](docs/cli.md) · [Agent skill](https://github.com/ENCHIGO/apple-pickup-skill) · [常见问题](#常见问题)

</div>

<br>

<p align="center">
  <img src="assets/screenshot.png" alt="Apple Pickup Watcher 桌面版截图：监控列表按型号分组，每组列出各家门店，有货的门店标成绿色、整组排在最前，无货的门店是灰字" width="900">
</p>

## 它做什么

| 特性 | 说明 |
| --- | --- |
| **三态库存，失败不装无货** | 每个目标只会是「有货 / 无货 / 未知」之一。被拦截、被限流、网络失败或响应结构变化时，显示**带原因的「未知」**并发出「监控当前不可信」告警，绝不静默显示成无货。 |
| **多门店、多型号一起盯** | 不同品类、不同门店的目标放在一个列表里，按型号分组，有货的门店标成绿色、整组排到最前。iPhone 按机型 → 容量 → 颜色三步选择，三步都可多选，勾选组合里目录中存在的型号一次全部加入；其他品类直接选型号，下拉框都支持搜索。 |
| **关窗不退出** | 关闭窗口收进系统托盘，Rust 后台继续查询与提醒，发售前挂几个小时也不用一直开着窗口。 |
| **多渠道到货提醒** | 系统通知、提示音，可选 [Bark](https://github.com/Finb/Bark)、飞书群机器人或 Discord Webhook。持续有货不重复提醒；可按设置自动打开购物袋。 |
| **型号目录可在线刷新** | 内置离线快照，一键从 Apple 购买页刷新当前品类的型号列表；已支持购买页里的新型号发售当天就能加入监控。 |
| **CLI 与 agent skill** | `apw` 命令输出 JSON / NDJSON，无需桌面环境；配套 skill 让 Codex 等 agent 直接查库存、等到货。 |

安装包只有 3 MB 上下（Linux AppImage 除外），Rust + Tauri 2 构建，React 界面。

## 快速开始

### 桌面版

到 [Releases](https://github.com/ENCHIGO/apple-pickup-watcher/releases/latest) 下载对应平台的安装包：

| 平台 | 安装包 | 说明 |
| --- | --- | --- |
| macOS | `.dmg`（Apple Silicon / Intel 各一份，别下错） | 未经 Apple 公证，首次打开被拦下时执行下面的命令 |
| Windows | `x64-setup.exe` / `.msi` | 未做代码签名，SmartScreen 提示时点「更多信息」→「仍要运行」 |
| Linux | `.AppImage` / `.deb` / `.rpm` | AppImage 需要先 `chmod +x` |

```bash
# macOS：清除下载隔离标记，只对这一个应用生效
xattr -cr "/Applications/Apple Pickup Watcher.app"
```

安装细节、Bark、飞书与 Discord 推送、配置文件位置见 [桌面版指南](docs/desktop.md)。

### CLI `apw`

```bash
git clone https://github.com/ENCHIGO/apple-pickup-watcher.git
cd apple-pickup-watcher
cargo install --path crates/apw-cli --locked   # 安装到 ~/.cargo/bin
```

只需要 stable Rust，不需要 Node、桌面环境或音频设备。预编译包可在 [CLI 构建记录](https://github.com/ENCHIGO/apple-pickup-watcher/actions/workflows/cli.yml) 的成功运行里下载（Artifacts，需登录 GitHub），包内含 skill 和文档。

### Agent skill

装好 Node.js LTS 后，用 [Skills CLI](https://github.com/vercel-labs/skills) 一条命令装进 Codex：

```bash
npx skills add ENCHIGO/apple-pickup-watcher --skill apple-pickup-watcher --agent codex --global
```

Claude Code 把 `codex` 换成 `claude-code`，去掉 `--global` 则装到当前项目。这条命令只装 skill，`apw` 仍需按上一节安装并加入 PATH，手动安装与管理见 [CLI 文档](docs/cli.md#安装-skill)。装好后在新会话里直接说：

> 用 $apple-pickup-watcher 查一下上海 Apple 直营店的 iPhone 512GB 库存，先列出可选机型让我选。

## 怎么用

### 桌面版三步

1. **添加目标**：点右上角「添加」，在右侧面板里选地区、门店、品类和型号，点面板底部的「添加」。门店可以一次勾选多家，每家各加一条。iPhone 按机型、容量、颜色逐步选择，三级都可以多选，勾选组合里目录中存在的型号会一次全部加入。可以加多条，不同品类、不同门店混着加。
2. **开始监控**：点「开始」，保持应用运行、电脑联网且不休眠；关窗会收进托盘继续跑。默认每 30 秒查一轮，下限 5 秒。
3. **收到提醒去官网买**：确认有货时弹系统通知、播提示音、发 Bark、飞书或 Discord 推送，可按设置打开购物袋。添加商品、选择取货门店、结账和付款由你在 Apple 官网完成。

持续有货不会每轮重复提醒，离开有货状态后再次有货才重新提醒。看到「监控当前不可信」时，列表里的「无货」不能当准信，先按提示排查原因。

### CLI / agent

```bash
apw regions                                                    # 支持的地区
apw stores   --locale zh_CN --search 上海                       # 门店编号
apw products --locale zh_CN --category iphone --search 512GB   # SKU
apw check    --locale zh_CN --store R359 --part 'MJTF4CH/A' --timeout 60    # 查一次，输出 JSON
apw watch    --targets targets.json --until-in-stock --timeout 300          # 持续监控，逐行 NDJSON
```

`check` 的返回形状如下（示例状态不代表实时库存）：

```json
{
  "schemaVersion": 1, "command": "check", "healthy": true, "anyInStock": false,
  "snapshot": [{
    "target": { "locale": "zh_CN", "storeNumber": "R359", "storeTitle": "上海-南京东路",
                "partNumber": "MJTF4CH/A", "productName": "iPhone 18 Pro 512GB 冰川蓝色" },
    "availability": { "kind": "out_of_stock" },
    "lastCheckedMs": 1789000000000, "consecutiveFailures": 0
  }]
}
```

`availability.kind` 是 `in_stock` / `out_of_stock` / `unknown` 三者之一，`unknown` 一定带 `reason`（如 `blocked`）。退出码 0 只代表查询成功，**不等于有货**；查询失败、缺失结果和超时都不能当作无货。批量目标格式、`watch` 事件类型、退出码与 `apw schema` 见 [CLI 文档](docs/cli.md)。

## 支持范围

- **品类**：iPhone（18 Pro / 18 Pro Max、Duo、17、Air、17e、16）· iPad（Pro、Air、iPad、mini）· Mac（MacBook Air / Pro / Neo、iMac、Mac mini、Mac Studio、Studio Display）· Apple Watch（Series、SE、Ultra、Hermès）
- **地区**：中国大陆 · 中国香港 · 中国台湾 · 日本 · 韩国 · 新加坡 · 马来西亚 · 泰国 · 印度 · 阿联酋 · 澳大利亚 · 美国 · 加拿大 · 墨西哥 · 英国 · 德国 · 法国 · 意大利 · 西班牙 · 荷兰 · 比利时 · 奥地利 · 瑞士 · 瑞典 · 土耳其，共 25 个。巴西和中国澳门有直营店，但官网不提供到店取货查询，暂不支持。
- **平台**：macOS（Apple Silicon / Intel）· Windows x64 · Linux x86_64

具体型号和门店取决于内置目录与当地 Apple 在线商店；新增购买页的机型需要更新程序。支持某地区不代表每次查询都能成功。Apple Watch 按表壳监控，查询时会自动附带同页的一条表带零件号，因为 Apple 的取货接口只把「表壳 + 表带」当作可售组合（[说明](docs/desktop.md#apple-watch-按表壳监控)）。

## 自动代理池（此功能分支）

Windows x64 本地分支安装包（固定槽位、单次失败淘汰、立即切换）：[EXE 安装程序](build-output/auto-proxy-pool-fast-failover/Apple-Pickup-Watcher-0.7.0-auto-proxy-pool-fast-failover-x64-setup.exe) · [MSI 安装程序](build-output/auto-proxy-pool-fast-failover/Apple-Pickup-Watcher-0.7.0-auto-proxy-pool-fast-failover-x64.msi) · [SHA-256 校验](build-output/auto-proxy-pool-fast-failover/SHA256SUMS.txt)。此分支沿用应用版本号 0.7.0，文件名中的 `auto-proxy-pool-fast-failover` 用于区分本次修订构建，不是上游正式发布。安装前请先从托盘退出旧程序；选择一种安装方式即可。安装包没有配置 Windows 代码签名，系统可能提示未知发布者。

在桌面端「设置 → 网络」开启自动代理池。默认关闭，不改写原有手动代理列表；关闭后恢复手动列表及原来的直连线路。此功能仅接入桌面后台，不改变 CLI 的代理参数语义。

- **仅代理查询**：启用后不会添加直连库存查询线路；启动时池为空也显示带原因的「未知」，不会回退直连。来源列表下载独立使用 HTTPS，系统通知及推送不经过候选代理。
- **目标 5 条不同 IP 的候选线路**：按来源提供的在线率降序、延迟升序补位，缺少指标的不虚构指标。候选不足就显示实际数量，不能保证免费代理始终有 5 条可用。收到 HTTP 响应也不等于能查到库存。
- **固定槽位轮转与立即切换**：按 A → B → C → D → E → A 轮转。一次实际库存查询失败（连接失败、超时、HTTP 541 / 403 / 429 等错误，或库存响应无法识别）即淘汰该地址，不在原线路重试、不等待设定的轮询间隔，立即尝试下一非空槽位。同时通知后台优先从缓存候选补位；B 的替换地址仍在 B，不插队、不挪动 C / D / E。查询成功后才进入正常轮询等待；可信的「无货」及「未开放取货」也算查询成功，失败或缺失结果绝不当作无货。每次逻辑查询对每个槽位最多尝试一次，全部失败或空池则返回带原因的未知并按现有调度退避，避免无限轮转。保留出站最小间隔和每线路预算，所以「立即」不是取消限速；本地冷却 / 预算等待本身不算失败。其余线路的 Cookie、预算与冷却不重置，被淘汰地址 30 分钟内不再加入。手动代理模式策略不变。
- **后台维护**：默认每 5 分钟刷新来源、只填空位，窗口隐藏后仍在 Rust 后台执行。临时来源错误不清空已有线路；「更新订阅」只更新备用候选并补足空位，不强制更换当前代理，手动更新至少间隔一分钟。

两种来源可选：

1. **公开订阅（默认）**：[monosans](https://github.com/monosans/proxy-list) 和 [Proxifly](https://github.com/proxifly/free-proxy-list) 的公开列表。无需安装 Node.js / Chrome。monosans 的 `timeout` 是来源整次检测耗时，不是本机 ping；Proxifly 的分数不当作延迟。这些源未提供这里要求的 90% 历史在线率，**不声称满足 Proxy5 的 50ms / 90% / 10 分钟筛选条件，也不保证长期稳定**。
2. **[Proxy5 网页表格](https://proxy5.net/cn/free-proxy)**：目前支持 Windows 已安装 Chrome 与 Node.js 22+。使用应用缓存目录中的独立可见 Chrome 配置，正常打开网页、设置「≤50ms、快速、≥90%、最近 10 分钟」、按在线率降序读取渲染表格，不单独抓取站点 JSON，不接入日常浏览器。验证页会暂停自动获取，需人工处理后手动刷新；不会自动点击验证或切换身份。站点指标仅为其展示值；调查期间其公开快照标注展示指标含生成占位值，**不能作为真实延迟或在线率保证**。网页结构变化或验证未通过时，此来源不可用。

自动来源只接收公共 IP、支持的代理协议且不含账号密码的地址；拒绝本地/私有地址和主机名，避免公开列表指向本机或内网。免费代理由不受信任的第三方运营；仅用于公开库存查询，不用于 Apple ID 登录、付款或下单，TLS 证书校验不会关闭。来源成功下载并不证明其中代理从你的网络可连，也不证明 Apple 接受该出口。

## 购买助手：第一阶段（此功能分支）

Windows x64 第一阶段安装包：[EXE 安装程序](build-output/purchase-assistant-stage1/Apple-Pickup-Watcher-0.7.0-purchase-assistant-stage1-x64-setup.exe) · [MSI 安装程序](build-output/purchase-assistant-stage1/Apple-Pickup-Watcher-0.7.0-purchase-assistant-stage1-x64.msi) · [SHA-256 校验](build-output/purchase-assistant-stage1/SHA256SUMS.txt)。此包包含稳定版自动代理池和下述购买助手功能；上面链接的 `auto-proxy-pool-fast-failover` 旧安装包仍保留，不包含购买助手。本次沿用版本号 0.7.0，以文件名中的 `purchase-assistant-stage1` 区分，不是上游正式发布。安装前请先从托盘退出旧程序，EXE / MSI 二选一；安装包未配置 Windows 代码签名，系统可能提示未知发布者。

此节说明 `feat/purchase-assistant` 的第一阶段功能：只做专用浏览器准备、优先级和到货开页，不加购、不选取货方式、不填写地址或付款资料、不提交订单。桌面实际拖拽、Chrome 登录保持和完整浏览器操作链路仍需实机验收，离线测试和安装包构建成功不等于这些流程已经验证。

1. 先把日本站 iPhone Duo **512GB / 1TB** 的目标商品和你接受的门店加入监控。
2. 打开「设置 → 购买助手 · 第一阶段」。商品按 SKU 合并，门店仍是你加入监控的那些；拖动调整商品优先级，也可使用上移 / 下移按钮。初始沿用添加顺序，不预设容量或颜色优先级，设置会保存。買取価格尚未接入，未来只提供参考，由你自行排序。
3. 选择结账路径。默认 **Apple Account**：点「打开账号准备窗口」，在专用 Chrome 中手动登录并自行确认登录状态。也可随时切换 **游客**：点「打开全新游客窗口」检查独立的临时会话。两者不是同一个浏览器资料目录；游客每次开页创建新的目录并使用隐身窗口，不继承账号路径的登录，也不会复用上一次游客准备窗口。这里尚不自动点击官网的游客结账按钮。
4. 开启「到货后按优先级打开商品入口」，再开始监控。助手由 Rust 后台接收真实到货事件，等同一轮的完整库存快照后，按优先级挑选一个本轮明确有货的 SKU 和其命中的已监控门店；同轮持续有货的高优先级商品也参与选择。请求失败或旧库存不作为候选，不更换到未监控门店。同 SKU 多店命中时沿用目标添加顺序，不另做门店排序。
5. 专用 Chrome 打开官方 SKU 入口后，请手动核对页面商品和门店。本阶段锁定的是助手任务中的命中门店，**并没有在网页上选中自提门店**；浏览器启动成功也不代表网页加载成功、规格已经核验或购买成功。若启用时商品已持续有货，助手等待新的到货事件；需要重新检查可手动停止再启动监控。

**网络和会话隔离**：库存查询继续沿用原代理策略；购买 Chrome 显式使用 `--no-proxy-server`，不读取库存代理池、不共享 Proxy5 浏览器或日常 Chrome 资料目录、不开放远程调试端口，也不要求 Node.js。它使用本机网络，但无法改变系统 VPN、透明代理或路由器出口。需要已安装标准路径下的 Chrome；未找到 Chrome、资料目录不可写或进程启动失败会明确报错，不偷偷回退到日常浏览器。

**去重和停止**：每次应用启动最多自动开页一次；其他到货、暂停 / 重启监控、开关助手均不会在已开页后重新导航。已开购买页后，即使停止助手，本次运行也继续抑制旧的「有货时打开购物袋」，避免打断购买。停止助手会取消尚未执行的自动开页任务，不关闭 Chrome、不停止库存监控。手动准备窗口不消耗自动开页机会；Chrome 启动失败会显示原因，之后有新的到货事件时可以再尝试，不自动循环重试。

**资料保护**：应用设置只保存启用开关、结账路径和商品排序，不保存 Apple 密码、地址、卡号、安全码或验证码。账号路径的登录 Cookie 等仍由 Chrome 保存在应用本地数据目录的 `purchase-browser/account` 中；该目录包含敏感登录会话，不要上传或共享。游客目录在 `purchase-browser/guest` 下，目前不自动清理残留目录。人机验证、二次验证和支付认证均交给用户，不绕过验证。数量 1、不换购、不加 AppleCare 是后续加购阶段的目标，本阶段不声称已经在官网设置这些选项。

## 常见问题

### 为什么 apple-store-helper 一直显示「无货」，官网明明有货？

它依赖的 `/shop/fulfillment-messages` 接口已经失效，对请求返回 HTTP 541 拦截页；而它把请求失败当作无货处理，于是界面看起来一切正常，只是永远无货。本项目改用 `/shop/retail/pickup-message` 查询，并把查询失败保留为带原因的「未知」，接口再变时你会看到告警，而不是一屏假的「无货」。

### 「未知」「待查询」和「无货」有什么区别？

「待查询」是还没完成首次查询；「未知」是这次查询没有取得明确结果，原因可能是拦截、限流、网络失败或响应结构变化；「无货」是查询得到了明确的不可取货结果。只有最后一种才是真的没货。新机发售前还可能看到「未开放取货」：Apple 还没开放这个型号的到店取货，开放后会自动变成有货或无货。

### 程序报 HTTP 541 或「请求被拦截」，浏览器打开官网却正常？

把它当作查询失败，不要据此判断库存。原因是 Apple 按每个网络出口 IP 限制取货查询的次数：不间断发到约 30 次就开始 541，之后十几分钟内怎么发都是 541。v0.4.2 起程序把同城门店合并成一次请求，并按预算控制发送节奏，预算不够时自动拉长间隔并在界面上说明；被拦后先冷却再探测。升级后仍持续被拦，请附版本、地区、门店 / SKU 与脱敏日志提交 [Issue](https://github.com/ENCHIGO/apple-pickup-watcher/issues)。同一出口 IP 上别的程序或浏览器的查询也算在这个额度里。要突破单个 IP 的额度，可以在设置里填代理地址（CLI 用 `--proxy`）：每个代理是一条额外线路，被拦时自动换下一条。

### 关闭窗口后还会提醒吗？

会。关闭窗口只是收进系统托盘，后台继续查询和提醒；从托盘菜单「退出」才会停止。电脑需要联网并保持唤醒。

### 它会自动下单吗？能保证买到吗？

不会，也不能。它查询库存并提醒，可按设置打开购物袋；此分支的购买助手还支持专用 Chrome、商品排序和到货打开 SKU 入口，但不自动加购、选门店、结账或付款，这些仍由你在 Apple 官网完成。库存可能在提醒后变化，程序不预留库存。

### 怎么在手机上收到提醒？

在 iPhone 上装 [Bark](https://github.com/Finb/Bark)，把它给你的推送地址填进设置里的「推送地址」，点「测试提醒」确认整条链路通畅。安卓手机或想在飞书群里收，就给群添加一个自定义机器人，安全设置选关键词「有货」，把 webhook 地址也填进「推送地址」，步骤见[桌面版指南](docs/desktop.md#飞书群机器人推送)。Discord 可在服务器设置的「连携服务 → Webhooks」中创建，然后把完整 Webhook URL 填进同一列表。程序会自动识别 Bark、飞书和 Discord；要推到几台手机或几个群，点「添加推送地址」一行填一个。推送失败不会改变库存判定。

### 查询间隔为什么默认 30 秒？

门店库存不会在几秒内反复横跳，默认 30 秒足够应付发售抢购。设置里可以分别填写最短和最长间隔，例如 60–90 秒；每轮结束后都会在范围内重新随机。下限 5 秒；最短值更小时后端会按 5 秒处理，最长值小于最短值时按固定的最短值处理。这个范围不是保证：Apple 按出口 IP 限制查询次数，程序会按预算把实际间隔拉长（每个城市每轮一次请求，稳态大约每分钟一次），窗口顶部的状态行会显示下一轮的时间。请不要用它做批量抢购牟利，那只会让这条路对所有人都失效。

更多：[桌面版指南](docs/desktop.md) · [CLI 文档](docs/cli.md) · [开发与维护](docs/development.md)

## 文档

| 文档 | 内容 |
| --- | --- |
| [桌面版指南](docs/desktop.md) | 安装、监控与提醒规则、型号目录、Bark、飞书与 Discord 推送、配置文件、常见问题 |
| [CLI 与 agent skill](docs/cli.md) | 构建安装、命令、JSON / NDJSON 格式、批量目标、退出码 |
| [开发与维护](docs/development.md) | 工具链、检查命令、代码结构、真实接口契约测试、发布流程 |
| [站点维护](docs/discoverability.md) | 项目主页的构建、部署与搜索收录约定 |
| [Agent skill](https://github.com/ENCHIGO/apple-pickup-skill) | 给 agent 读的使用说明 |

## 来源与许可

本项目是 [hteen/apple-store-helper](https://github.com/hteen/apple-store-helper)（GPL-3.0）的 Rust + Tauri 重写版本，按 **GPL-3.0-or-later** 发布。原始许可见 [LICENSE](LICENSE)，派生关系、原作者版权声明与修改摘要见 [NOTICE](NOTICE)。如果原项目对你仍然可用，请优先支持原作者。

本项目与 Apple Inc. 无关联，未获其授权或认可。仅供个人查询，不预留库存、不保证购得，最终库存与取货信息以 Apple 官网为准。因使用本工具造成的任何后果由使用者自行承担。

如果它帮你等到了想要的那台机器，欢迎点个 ⭐ 让更多人看到。
