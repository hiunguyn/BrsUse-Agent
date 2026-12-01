<div align="center">

<img src="public/icons/icon-128.png" width="96" height="96" alt="BrsUse Agent icon" />

# BrsUse Agent (`brs`)

**Cho phép AI coding agent điều khiển trực tiếp trình duyệt Chrome-family thật của bạn — dùng sẵn phiên đăng nhập, cookie, extension và các tab đang mở.**

[![Version](https://img.shields.io/badge/version-1.0.0-093162?style=flat-square)](https://github.com/hiunguyn/BrsUse-Agent/releases)
[![Platforms](https://img.shields.io/badge/platforms-Linux%20%7C%20Windows%20%7C%20macOS-1f6feb?style=flat-square)](https://github.com/hiunguyn/BrsUse-Agent/releases)
[![Extension](https://img.shields.io/badge/Chrome%20MV3-125%2B-2ea043?style=flat-square)](#1-cài-browser-extension)
[![License](https://img.shields.io/badge/license-MIT-6e7681?style=flat-square)](package.json)

[English](README.md) · **Tiếng Việt**

</div>

---

## Tại sao nên dùng BrsUse Agent?

Đa số công cụ browser automation khởi chạy một trình duyệt headless trống rỗng — khiến AI agent liên tục vướng màn hình đăng nhập, thiếu cookie và hỏng phiên làm việc.

**BrsUse Agent** nối trực tiếp AI agent (**Claude Code, Antigravity, Codex, OpenCode, Cursor, VS Code, Windsurf, Gemini CLI và hơn 25 agent khác**) vào **trình duyệt thật bạn đang sử dụng**:

- **Dùng phiên thật, không phải đăng nhập lại** — Chạy thẳng trên profile Chrome, Brave, Edge, Vivaldi, Opera hoặc Chromium của bạn; giữ nguyên SSO, cookie và extension sẵn có.
- **Tối ưu token cho AI (3 mode đọc UI)** — Dàn ý gọn (`compact` kèm `e*` ref bền vững + `diff`/`delta`/`find`), cây Accessibility chuẩn Playwright (`aria`), và chụp DOM bằng CDP (`dom_snapshot` đọc được **closed Shadow DOM** & tọa độ layout).
- **Code Mode & CLI đầy đủ** — Chạy cả kịch bản nhiều bước giống Playwright bên trong sandbox **QuickJS** (`execute`) chỉ với 1 lần gọi, hoặc gọi lẻ từng trong số 27+ tool ngay từ CLI / MCP.
- **Human-in-the-Loop (`handoff` & `demonstrate`)** — Agent tự tạm dừng và bàn giao tab lại cho bạn xử lý đăng nhập, 2FA, passkey, thanh toán hoặc CAPTCHA; hoặc ghi lại thao tác tay của bạn qua `demonstrate`.
- **Capture đa năng & Labs PDF** — Chụp ảnh trang/element, so sánh pixel diff, ghi log network (tự động che bí mật), log console, quay video tab `.mkv`, và xuất PDF theo bố cục in (`pdf`).
- **Tách biệt tab an toàn** — Agent mặc định mở tab nền có gom nhóm gọn gàng; chỉ chạm vào tab bạn đang xem khi bạn cho phép (`borrow_active` → `release`).
- **Đa nền tảng & Hỗ trợ WSL/Remote** — Binary `brs` native cho Linux, Windows, macOS và chế độ `--remote` dùng qua WSL2, SSH, Docker hoặc máy dev từ xa.

---

## Cài đặt nhanh (Quick Install)

### 1. Cài Browser Extension

1. Tải **`brs-extension.zip`** từ [Latest Release](https://github.com/hiunguyn/BrsUse-Agent/releases/latest) (hoặc dùng thư mục `dist/` nếu build từ mã nguồn).
2. Mở `chrome://extensions` (hoặc `brave://extensions`, `edge://extensions`) trên trình duyệt Chrome-family (Chromium 125+).
3. Bật **Developer mode** (góc trên bên phải).
4. Kéo-thả file `brs-extension.zip` thẳng vào trang — hoặc giải nén rồi bấm **Load unpacked**.

### 2. Cài CLI `brs`

Chạy đúng **1 lệnh** để tự động tải binary đúng hệ điều hành (kiểm tra SHA-256), thêm vào `PATH`, cấu hình AI agent và pair với extension:

**Linux / macOS:**

```bash
curl -fsSL https://raw.githubusercontent.com/hiunguyn/BrsUse-Agent/master/install.sh | bash
```

**Windows (PowerShell):**

```powershell
irm https://raw.githubusercontent.com/hiunguyn/BrsUse-Agent/master/install.ps1 | iex
```

<details>
<summary><b>Cài thủ công từ file nén (không dùng script)</b></summary>

Tải trực tiếp từ [GitHub Releases](https://github.com/hiunguyn/BrsUse-Agent/releases/latest):

- **Linux (x64):**
  ```bash
  mkdir -p ~/.local/bin
  curl -fsSL https://github.com/hiunguyn/BrsUse-Agent/releases/latest/download/brs-linux-x64.tar.gz \
    | tar -xz -C ~/.local/bin
  chmod +x ~/.local/bin/brs
  ~/.local/bin/brs install
  ```
- **macOS (Apple Silicon — M1/M2/M3/M4):**
  ```bash
  mkdir -p ~/.local/bin
  curl -fsSL https://github.com/hiunguyn/BrsUse-Agent/releases/latest/download/brs-macos-arm64.tar.gz \
    | tar -xz -C ~/.local/bin
  chmod +x ~/.local/bin/brs
  ~/.local/bin/brs install
  ```
- **macOS (Intel x64):**
  ```bash
  mkdir -p ~/.local/bin
  curl -fsSL https://github.com/hiunguyn/BrsUse-Agent/releases/latest/download/brs-macos-x64.tar.gz \
    | tar -xz -C ~/.local/bin
  chmod +x ~/.local/bin/brs
  ~/.local/bin/brs install
  ```
- **Windows (PowerShell):**
  ```powershell
  $dir = "$env:USERPROFILE\.local\bin"
  New-Item -ItemType Directory -Force -Path $dir | Out-Null
  Invoke-WebRequest "https://github.com/hiunguyn/BrsUse-Agent/releases/latest/download/brs-windows-x64.zip" -OutFile "$env:TEMP\brs.zip"
  Expand-Archive "$env:TEMP\brs.zip" -DestinationPath $dir -Force
  Remove-Item "$env:TEMP\brs.zip"
  if (($env:Path -split ';') -notcontains $dir) { $env:Path = "$dir;$env:Path" }
  & "$dir\brs.exe" install
  ```

</details>

### 3. Kết nối Agent & Trình duyệt

`brs install` mở menu tương tác ưu tiên **Claude Code**, **Antigravity**, **Codex** (cùng 30+ agent khác — dùng Space/Tab để chọn, Enter để xác nhận), tự ghi cấu hình MCP, thêm `brs` vào `PATH` và pair với extension.

- **Cùng OS (profile Chrome/Brave/Edge mặc định):** `brs install` tự mở trang onboarding của extension và pair tự động.
- **WSL2 + Brave/Chrome Windows hoặc `--user-data-dir` riêng:** Chạy `brs pair`, copy mã 8 ký tự → mở **BrsUse Agent → Extension options** trên trình duyệt → dán mã → bấm **Connect**.
- **Kiểm tra kết nối:**

```bash
brs status
```

---

## Tính năng chi tiết

### 1. Ba chế độ đọc giao diện (`snapshot`)

Thay vì đổ hàng MB HTML thô vào context của model, `snapshot` cung cấp 3 mode tối ưu theo từng tình huống:

| Mode | Cách gọi | Phù hợp khi | Khả năng chính |
|---|---|---|---|
| **`compact`** *(mặc định)* | `snapshot()` | Điều hướng & thao tác hằng ngày | Sinh ref bền vững (`e1`, `e12`), tự khoanh vùng `<main>`/modal, gộp iframe (`MAX_FRAMES=8`), hỗ trợ `diff`, `delta`, `find`, `interactive`, `scope: "viewport"` |
| **`aria`** | `snapshot({ mode: "aria" })` | Đọc đầy đủ cây ngữ nghĩa | Cây ARIA đầy đủ chuẩn Playwright (`a*` refs), hỗ trợ `within` selector & `depth` |
| **`dom_snapshot`** | `snapshot({ mode: "dom_snapshot" })` | Web Components & tọa độ layout | Gọi CDP `DOMSnapshot.captureSnapshot` kèm 16 computed styles, bounding box, đọc được **closed Shadow DOM** & OOPIF |

### 2. Chế độ Script Sandbox (`execute`)

Chạy chuỗi nhiều bước ngay trong sandbox **QuickJS** nội bộ (chế độ MCP mặc định chỉ expose `execute`, `status`, `tabs` để giữ gọn context):

```js
await page.goto("https://example.com");
const ui = await snapshot({ interactive: true });
await ref("e4").fill("hello@example.com");
await ref("e5").click();
await page.waitForLoadState("load");
return { url: page.url(), title: await page.title(), diff: await snapshot({ diff: true }) };
```

Các biến toàn cục sẵn có trong `execute`:
- `page` — API giống Playwright (`goto`, `url`, `title`, `content`, `evaluate`, `locator`, `getByRole`/`Text`/`Label`/`Placeholder`, `frameLocator`, `keyboard`, `mouse`, `screenshot`, `pdf`, `goBack`/`Forward`/`reload`, `close`)
- `snapshot(options?)` & `ref("e12")` — Đọc snapshot và lấy locator theo ref
- `context` — `newPage()`, `pages()`
- `handoff(message, opts?)` & `demonstrate(message)` — Bàn giao cho người dùng hoặc ghi lại luồng thao tác
- `screenshotWithLabels()`, `screenshotDiff({ baseline })`
- `network.*`, `pageConsole.*`, `webmcp.*`, `files.*`, `state` (lưu JSON qua nhiều lần `execute` trên cùng tab), và `brs.<tool>(args)`

### 3. Chụp ảnh, Network, Console, Quay video & Xuất PDF (Labs)

- **Kiểm chứng trực quan:** `screenshot` (viewport, `fullPage`, theo element/ref, hoặc vùng `clip`) và `screenshot_diff` (so sánh khác biệt điểm ảnh với ảnh mẫu).
- **Network & Console:** `network` ghi HTTP request/response (tự động che token/bí mật); `console` bắt log và lỗi JS trên trang.
- **Quay màn hình tab:** `recording` ghi lại tab nền hoặc tab thường qua CDP screencast thành file `.mkv` (hỗ trợ transcode qua `ffmpeg` nếu có).
- **Save pages as PDF (Labs):** Bật **Save pages as PDF** trong **Extension options** (`settings.html`) và restart agent để dùng tool `pdf` / `page.pdf({ path })` qua `Page.printToPDF`.

### 4. Tương tác cùng người dùng & Bảo mật

- **`handoff`:** Tạm dừng khi gặp trang login, 2FA, passkey, xác nhận thanh toán hoặc CAPTCHA, thông báo để bạn thao tác xong rồi agent chạy tiếp.
- **`demonstrate`:** Ghi lại các cú click, chọn option và điền form (không bao giờ ghi mật khẩu) để agent học luồng thực tế.
- **Bảo mật mặc định:** Kiểm tra chặt WebSocket Origin (`UNPACKED_EXTENSION_ID` + `BRS_EXTENSION_ORIGINS`), mã hóa ghép nối ECDH P-256 (`brs-pairing-v3`), kiểm tra Host loopback và chặn lệnh CDP nguy hiểm hoặc điều hướng vào trang `chrome://` / Chrome Web Store.

### 5. Tùy chỉnh trong Extension (`settings.html`)

Mở **BrsUse Agent → Extension options** để cấu hình:
- **Vị trí & dọn tab:** Mở tab ở cửa sổ hiện tại/cửa sổ riêng, gom nhóm & tự thu gọn tab, tự đóng tab nhàn rỗi (`idleMinutes`), tắt tiếng tab agent và bật/tắt thông báo handoff.
- **Nhập liệu giống người (`humanInput`):** Giả lập di chuyển chuột và tốc độ gõ tự nhiên.
- **Labs:** Bật/tắt thử nghiệm `Save pages as PDF`.
- **Advanced:** Đổi địa chỉ relay (`localhost:19988` hoặc server `--remote`) và quản lý mã pairing.

---

## Toàn bộ lệnh CLI & Tool

### Lệnh thiết lập & quản lý daemon

| Lệnh | Chức năng |
|---|---|
| `brs install [flags]` | Cài đặt binary, thêm cấu hình MCP vào AI agent và pair với extension |
| `brs pair` | In mã pairing 8 ký tự dùng 1 lần (hết hạn sau 10 phút) và chờ trình duyệt kết nối |
| `brs pair --list` | Liệt kê các trình duyệt đã pair và thời gian hoạt động gần nhất |
| `brs pair --revoke <browser>` | Hủy pair một trình duyệt theo id, tên hoặc profile |
| `brs status [--json]` | Kiểm tra trạng thái relay, trình duyệt đang nối, pairing, tab và agent đã cấu hình |
| `brs extension` | In hướng dẫn nạp extension (`dist/`) vào trình duyệt |
| `brs set hostname <127.0.0.1\|0.0.0.0>` | Giới hạn relay ở localhost (mặc định) hoặc mở cho máy khác kết nối |
| `brs serve` | Chạy relay ở foreground (mặc định agent tự khởi chạy khi cần) |
| `brs restart` | Khởi động lại relay nền mà vẫn giữ nguyên các tab agent đang mở |
| `brs mcp` | Khởi chạy MCP server (stdio) cho AI agent |
| `brs tools` | Liệt kê tất cả tool điều khiển trình duyệt |
| `brs show [tab] [--json]` | Đưa tab đang chờ người dùng xử lý (`handoff`) lên phía trước |
| `brs uninstall` | Gỡ `brs` khỏi các agent, dừng relay và xóa file đã cài |
| `brs version` / `--version` | Xem phiên bản `brs` hiện tại |

**Các cờ phổ biến của `brs install`:**
- `-a, --agent <name>...` — Cấu hình thẳng không cần hỏi (`claude`, `antigravity`, `codex`, `opencode`, `cursor`, `vscode`, `windsurf`, `gemini`, `*` cho tất cả, `none` để in snippet MCP stdio)
- `-y, --yes` — Tự động thêm vào mọi agent tìm thấy trên máy
- `--remote` — Mở relay cho trình duyệt ở máy khác kết nối và in địa chỉ + mã pairing
- `--no-open`, `--no-wait`, `--wait-seconds <sec>`, `--no-modify-path`

### Gọi trực tiếp từng tool qua CLI

Mọi browser tool đều gọi được từ terminal (xem chi tiết từng tool bằng `brs <tool> --help`):

```bash
brs navigate https://news.ycombinator.com          # Mở tab nền và in tab ID
brs snapshot --tab 12 --interactive                # Quét các phần tử tương tác kèm ref
brs click e15 --tab 12                             # Click phần tử ref e15
brs fill e3 "rust browser automation" --tab 12     # Điền text vào ô input ref e3
brs screenshot --tab 12 --output page.png          # Lưu ảnh chụp màn hình ra page.png
brs execute --tab 12 --code "return await page.title()"
brs tabs close --tab 12                            # Đóng tab agent khi xong
```

Cờ dùng chung: `--tab <id>`, `--json '<object>'`, `--output <path>`.

### Danh sách 27 Browser Tools (+ Labs `pdf`)

<details>
<summary><b>Xem toàn bộ 27 tool tích hợp (+ Labs <code>pdf</code>)</b></summary>

| Nhóm | Tools | Công dụng |
|---|---|---|
| **Phiên & Tab** | `status`, `tabs`, `navigate`, `show` | Kiểm tra relay, liệt kê/mở/đóng/gom nhóm/mượn/trả tab, điều hướng URL |
| **Đọc & Kiểm tra** | `snapshot`, `eval`, `webmcp` | Snapshot `compact`/`aria`/`dom_snapshot`, chạy JS trong trang, gọi WebMCP (`navigator.modelContext`) |
| **Tương tác** | `click`, `fill`, `type`, `press`, `select`, `hover`, `drag`, `scroll`, `dialog`, `upload`, `wait_for`, `emulate` | Click/nhập liệu chuẩn, kéo thả, upload file, xử lý alert/confirm, chờ điều kiện, giả lập thiết bị/viewport |
| **Thu thập & Xuất file** | `screenshot`, `screenshot_diff`, `network`, `console`, `recording`, `pdf` *(Labs)* | Chụp ảnh, pixel diff, bắt network có redact, bắt console, quay video `.mkv`, xuất PDF |
| **Tương tác người & Script** | `handoff`, `demonstrate`, `settings`, `execute` | Bàn giao xử lý tay, ghi thao tác người dùng, đọc/sửa settings, chạy script QuickJS |

</details>

---

## Trình duyệt & AI Agent hỗ trợ

- **Trình duyệt (Chromium 125+):** Google Chrome (Stable/Beta/Canary/Unstable), Brave, Microsoft Edge, Chromium, Vivaldi, Opera, Helium, Dia, Comet.
- **AI Agents (`brs install`):** Claude Code, Antigravity, Codex, OpenCode, Cursor, VS Code, Windsurf, Claude Desktop, Gemini CLI, Zed, Cline, Roo Code, Kilo Code, Goose, Amp, Kiro, Factory Droid, GitHub Copilot CLI, Warp, LM Studio, Qwen Code, Kimi Code CLI, Augment, Junie, CodeBuddy, Cortex, DSH, Hermes, Grok, Mistral Vibe, Qoder, Pi, WorkBuddy, Trae CN.

---

## Build từ mã nguồn

Yêu cầu [Bun](https://bun.sh) (`>=1.4`) và [Rust](https://rustup.rs) (Edition 2024):

```bash
# Cài dependencies JS, build extension ra dist/ và biên dịch Rust CLI
bun run setup
```

Kết quả build:
- **Extension:** `dist/` (`manifest.json`, `background.js`, `content.js`, giao diện & icon)
- **CLI Binary:** `rust/target/debug/brs` (hoặc `cd rust && cargo build --release -p brs`)

Chạy kiểm thử:

```bash
bun run typecheck && bun test
cd rust && cargo test --workspace
```
