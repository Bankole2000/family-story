# AGENTS.md — app

These instructions add to the repository root `AGENTS.md`; they never relax it. Read the root file first.

## What this app is
- Purpose: the installed Family Story app for Windows, macOS, Linux, Android and iOS.
- Kind: mobile client, desktop client
- Stack: Tauri 2 (ADR-008). The front end is Vue 3, TypeScript and Vite in `src/`, like web's; the Rust shell is `src-tauri/`, a Cargo workspace member (`family-story-app`). Minimum OS versions: iOS 14, Android 7.0 (API 24), Windows 10, macOS 10.15, current Ubuntu LTS (docs/TECHNICAL.md, Components), set in `src-tauri/tauri.conf.json`. Details in docs/TECHNICAL.md, Components.
- Depends on: api (over HTTP), `packages/api-contract` (the typed client) and `packages/ui` (shared components).

## Commands
Use this app's block in the README [Commands](../../README.md#commands) section. Run them from the repo root as `just app <recipe>` (recipes in `apps/app/justfile`, run in this folder). Android builds need `ANDROID_HOME`, `NDK_HOME` and `JAVA_HOME` (JDK 17+); iOS builds need macOS with Xcode.

## Layout
- `src/`: the front end. `src/config.ts` is public configuration (`VITE_*` only) with per-platform local defaults; `src/api-status.ts` is the `/health` call behind the start page.
- `src-tauri/`: the Rust shell. `src/lib.rs` builds the app (desktop `main.rs` and the mobile entry point call it); `tauri.conf.json` holds the window, bundle and minimum OS settings; `capabilities/` lists the permissions the front end has.
- `src-tauri/gen/android/`: the Android Studio project from `tauri android init`, committed as Tauri recommends. `src-tauri/gen/apple/` comes from `tauri ios init`, which only runs on macOS.
- `src-tauri/icons/`: Tauri's placeholder icons until the design provides real ones (regenerate with `pnpm tauri icon <source.png>`).

## Rules for this app
- Configuration: every variable in `.env.example` and everything in `tauri.conf.json` ships to users and is public; never put secrets here.
- Signing: no keystores, certificates, provisioning profiles or passwords in the repository or in `tauri.conf.json`. Signed builds are a human release step (docs/DEPLOYMENT.md).
- Call the api only through `createApiClient` from `@family-story/api-contract`, and build screens from `@family-story/ui`, so web and app share them.
- Permissions: add a plugin or capability only with the task that needs it (camera, photo library, upload and notifications are TASK-009), and grant the narrowest permission that works.
- Directories not to edit by hand: `src-tauri/gen/schemas/` (generated, ignored). Edit `src-tauri/gen/android/` and `gen/apple/` only for settings Tauri can't set from `tauri.conf.json`, and say so in the PR.
- The local port is 11424 (Tauri's 1420 under the local port rule); it is set in both `vite.config.ts` and `tauri.conf.json` (`build.devUrl`).
- Keep `tauri` (Cargo), `@tauri-apps/api` and `@tauri-apps/cli` on the same minor version, and only on releases older than pnpm's `minimumReleaseAge`; never add `minimumReleaseAgeExclude` entries.

## Release
Versioned separately; tags are `app-vX.Y.Z`. Record user-visible changes in this folder's CHANGELOG.md. Release steps are in docs/DEPLOYMENT.md; signed builds for mobile and desktop run in `.github/workflows/release.yml`, never on a developer machine or in an agent session.
