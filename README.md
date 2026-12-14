<div align="center">

<img src="docs/assets/hero.svg" alt="OpenFinite - model intelligence for OpenCode Go" width="100%" />

<br />
<br />

[![Tauri 2](https://img.shields.io/badge/Tauri-2-24C8DB?style=for-the-badge&logo=tauri&logoColor=white)](https://tauri.app)
[![Rust](https://img.shields.io/badge/Rust-backend-DEA584?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org)
[![React](https://img.shields.io/badge/React-19-61DAFB?style=for-the-badge&logo=react&logoColor=0B0A0F)](https://react.dev)
[![TypeScript](https://img.shields.io/badge/TypeScript-5.9-3178C6?style=for-the-badge&logo=typescript&logoColor=white)](https://www.typescriptlang.org)
[![Windows](https://img.shields.io/badge/Platform-Windows-0078D4?style=for-the-badge&logo=windows11&logoColor=white)](#)
[![Version](https://img.shields.io/badge/version-0.1.0-8B5CF6?style=for-the-badge)](#)

<br />

**A calm, evidence-first desktop dashboard for the OpenCode Go model catalog.**

Discover models · classify limits · detect changes · stay informed offline

<br />

[Highlights](#-highlights) · [Classification](#-classification-not-assumptions) · [Architecture](#-architecture) · [Build](#-build-from-source) · [Testing](#-testing)

</div>

---

> [!IMPORTANT]
> **Free is not the same as unlimited.** OpenFinite evaluates pricing, usage limits, availability and campaign status independently. Missing data stays `Unknown`; it is never silently promoted to `Unlimited`.

## ✨ Highlights

| | |
| :--- | :--- |
| **🔭 Dynamic discovery** | Reads the public OpenCode Go model catalog instead of shipping a hardcoded model list. |
| **🧬 Independent classification** | Pricing, usage, availability and campaign status are evaluated separately for every model. |
| **♾️ Strict unlimited evidence** | `Unlimited` requires explicit source evidence such as the Console limits table's `∞` marker. |
| **🕰️ Change intelligence** | Detects new models, unlimited gains/losses, pricing changes, regional changes and limited-time campaigns. |
| **💾 Local-first persistence** | Stores snapshots, history, source caches and preferences in a pure-Rust embedded database. |
| **📡 Resilient synchronization** | Timeouts, retries, single-flight protection, quality gates and last-known-good cache recovery. |
| **🖥️ Desktop-native** | Tauri 2 on Windows with a tray icon, native notifications, startup launch and a desktop widget. |
| **🧊 Calm by design** | Dark charcoal surfaces, restrained violet accents and information density without visual noise. |

## 🧠 Classification, not assumptions

Each model gets four independent classifications:

| Axis | Values | Rule |
| :--- | :--- | :--- |
| **Pricing** | `Free` · `Paid` · `Unknown` | Both input and output prices zero → `Free`. A positive known price → `Paid`. Anything incomplete → `Unknown`. |
| **Usage limit** | `Unlimited` · `Limited` · `Unknown` | `Unlimited` only with explicit evidence. Numeric Go allowances or documented free-tier request caps → `Limited`. No evidence → `Unknown`. |
| **Availability** | `Available` · `Region restricted` · `Temporary` · `Unknown` | Regional restrictions take precedence; limited-time offers are `Temporary`. |
| **Campaign** | `Limited time` · `Permanent` · `Unknown` | Only explicit source statements count. The absence of a note is **never** treated as permanence. |

The models endpoint's `go.monthly_usage: null` is not, by itself, proof of unlimited usage. OpenFinite cross-checks the public Console limits table and documentation.

## 📡 Data sources

| Source | What it contributes |
| :--- | :--- |
| [`/inference/go/v1/models`](https://opencode.ai/inference/go/v1/models) | Model IDs, names, pricing, context limits, Go allowances, region flags, training/ZDR flags |
| [Console Go limits](https://opencode.ai/console/go#limits) | Explicit `∞` allowances, monthly USD limits, limited-time and limited-region notes, request estimates |
| [Go documentation](https://opencode.ai/docs/console/go/) | Free and limited-time statements, plan context, privacy and availability notes |

OpenFinite reads only public pages. It does not collect API keys, account passwords or session tokens, and it does not call authenticated usage endpoints.

## 🖼️ The interface

<p align="center">
  <img src="docs/assets/dashboard.png" alt="OpenFinite overview dashboard" width="920" />
</p>

<p align="center"><sub>Overview · source health · recent changes · unlimited spotlight · free models</sub></p>

The desktop widget is a compact, semi-transparent companion that stays below normal windows, remains visible through Show Desktop (`Win+D`), can be snapped to a screen corner, locked in place, and resized from its edges.

## 📦 Windows desktop app

OpenFinite is a native Windows desktop application, not a web app running in a browser. Download the latest installer from the repository's [Releases](../../releases) page.

- `OpenFinite_0.1.0_x64-setup.exe` - per-user NSIS installer
- `openfinite.exe` - portable executable

> [!NOTE]
> Local builds are currently unsigned, so Windows SmartScreen may show a warning until a code-signing certificate is configured.

Pushing a `v*` tag runs the **Desktop release** GitHub Actions workflow, builds the Windows app, runs the Rust tests, and attaches the executable and installer to the GitHub Release.

## 🚀 Build from source

**Prerequisites:** Windows 10/11, WebView2, Node.js 20+, Rust stable and a Windows linker toolchain.

```bash
npm install
npm run tauri dev      # full desktop app with hot reload
npm run tauri build    # release executable + NSIS installer
```

Build artifacts:

```text
src-tauri/target/release/openfinite.exe
src-tauri/target/release/bundle/nsis/OpenFinite_0.1.0_x64-setup.exe
```

> [!TIP]
> On a GNU Windows toolchain, put your MinGW `bin` directory on `PATH` before building so Rust can find `gcc`, `ld` and `dlltool`. The generated app still uses the native Windows WebView2 runtime.

## 🏗️ Architecture

```mermaid
flowchart LR
    A["Models API"] --> N["Normalize + validate"]
    B["Console limits"] --> N
    C["Go documentation"] --> N
    N --> K["Classification engine"]
    K --> D["Change detection"]
    D --> S[("redb local store")]
    S --> U["React dashboard"]
    S --> W["Desktop widget"]
    S --> T["Tray + notifications"]
    H["HTTP client<br/>timeouts · retries · cache"] --> A
    H --> B
    H --> C
```

### Separation of concerns

```text
src/                         React UI
  components/                Reusable interface pieces
  pages/                     Overview · Unlimited · Free · Models · Changes · Settings · Widget
  layouts/                   App shell, sidebar, top bar
  hooks/                     Bootstrap, sync, live timestamps
  services/                  Typed Tauri API wrappers + formatting
  stores/                    UI and dashboard state
  types/                     Shared TypeScript contracts

src-tauri/src/               Rust backend
  commands/                  Typed Tauri command surface
  models/                    Domain types and settings
  parser/                    Models JSON · Console HTML · docs Markdown
  classifier/                Provider-extensible classification rules
  services/                  HTTP · sources · merge/sync · changes · scheduler · dashboard
  storage/                   redb repository + versioned migrations
  notifications/             Native notification policy
  widget.rs                  Desktop widget window behavior
  lib.rs                     Tauri setup, tray, lifecycle
```

## ✅ Testing

| Area | Coverage |
| :--- | :--- |
| Parsing | Realistic fixtures, missing fields, malformed and empty payloads |
| Classification | Unlimited vs free, region restrictions, temporary offers, conflicting evidence |
| Change detection | Unlimited gains/losses, pricing, regions and catalog membership |
| Persistence | Snapshot recovery, offline startup, settings, source cache and migrations |
| Live smoke tests | Opt-in checks against the real public sources |

```bash
cd src-tauri
cargo test

# Explicitly opt in to live network checks
cargo test --test live_sources -- --ignored --nocapture
```

The live suite currently validates the public catalog end to end, including a complete local snapshot.

## 🔒 Privacy

- No account required.
- No credentials stored.
- Only public documentation and catalog pages are fetched.
- All history and preferences remain on the local machine.
- Network access lives in Rust; the frontend has no arbitrary browser network capability.

## 🧭 Design principles

> **Evidence over vibes.** A pretty badge is never worth more than a correct `Unknown`.
>
> **Local-first.** The interface should open instantly and remain useful when the network is not.
>
> **Calm software.** Dense information, quiet surfaces, deliberate motion.

---

<div align="center">
  <sub>Built with Tauri · Rust · React · TypeScript · Tailwind CSS · redb</sub>
  <br />
  <sub>Made for the OpenCode ecosystem.</sub>
</div>
