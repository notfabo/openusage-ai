# AGENTS.md

## Project Overview

This project is a Windows-first desktop app inspired by the general idea of OpenUsage..

The app tracks LLM/AI tool usage quotas in a compact desktop panel.

Primary target:
- Windows 10/11
- Local personal use on the developer's own PC
- Future possibility of GitHub/public release, but not now

## Tech Stack

Frontend:
- React
- TypeScript
- Vite
- Zustand
- TailwindCSS

Desktop shell/backend:
- Tauri v2
- Rust
- Windows system tray
- Tauri commands
- Local HTTP API

## Architecture Rules

Rust/Tauri owns:
- desktop shell behavior
- system tray
- window show/hide/focus behavior
- global shortcut
- UsageService
- local HTTP API
- future config/storage/proxy/credentials logic

React owns:
- UI rendering
- settings screen
- usage cards
- loading/error states
- invoking Tauri commands

Do not move core usage calculation rules into the React UI.

## Current Implemented State

Already implemented:
- Base Tauri + React + TypeScript app
- UI with mocked provider usage cards
- Zustand usage state
- Windows system tray
- UsageService in Rust
- Tauri command returning UsageSnapshot
- Local HTTP API:
  - GET http://127.0.0.1:6736/usage
- API returns mocked providers with source: "mock"
- Production build currently passes

Needs confirmation/correction:
- Window behavior should match Discord/Slack:
  - minimize should minimize normally to Windows taskbar
  - clicking X should hide the window, not exit the app
  - app should remain running in system tray
  - app should only fully exit from tray menu item "Sair" or "Fechar"
- Global shortcut Ctrl+Shift+U may still need to be implemented or verified

## Usage Data Contract

The common contract is UsageSnapshot.

The frontend and local HTTP API should use the same data shape.

Provider data must remain normalized before reaching the UI.

Mock providers must always be clearly marked with:

source: "mock"

Do not add real providers until explicitly requested.

## Local API Rules

The local API is for personal local use only.

Rules:
- Bind only to 127.0.0.1
- Never bind to 0.0.0.0
- Default port: 6736
- Endpoint:
  - GET /usage
- Reuse UsageService
- Do not duplicate mock data
- If the port is busy, the app must not crash

## Development Commands

Use npm unless the project has clearly been migrated to another package manager.

Common commands:

```bash
npm install
npm run tauri dev
npm run build
npm run tauri build
```

Before considering a task complete:

TypeScript must compile
Rust must compile
npm run tauri build should pass when relevant
Implementation Style

Prefer small, incremental changes.

Do not rewrite the entire UI unless explicitly asked.

Do not introduce unnecessary dependencies.

When adding a new service, keep it small and focused.

When adding Rust DTOs exposed to TypeScript, use serde and keep JSON fields camelCase.

Prefer explicit error handling over panics.

Do Not Implement Unless Explicitly Asked

Do not implement yet:

real OpenAI provider
real Claude/Anthropic provider
real Cursor provider
real Copilot provider
real Gemini provider
API keys
login
cloud sync
encryption
installer
auto updater
GitHub release workflow
landing page/site
paid/public distribution logic
Current Next Phase

Next intended phase:
Fase 6 - local settings/configuration.

But before Fase 6, verify/fix:

Discord-like window behavior
Ctrl+Shift+U global shortcut

Then implement settings:

refreshIntervalMinutes
localApiEnabled
localApiPort
proxy placeholder
credentials placeholder
config persistence in local app data