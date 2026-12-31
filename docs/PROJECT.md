# Hubby · V1 product definition

A desktop reader for people who want to choose their sources, check new publications and find older links without a recommendation feed. Kubuntu is the release target. Preserve a path to Windows and macOS without promising V1 builds.

## Workflows and acceptance

| ID | A user can | V1 acceptance |
|---|---|---|
| P01 | Follow a channel ID or RSS/Atom URL locally | Subscribe without an application account, Google credentials or a dedicated server. Reopening retains subscriptions. |
| P02 | Catch up across sources | Display a chronological home feed, separate video and article views and per-source browsing. Missing dates and thumbnails do not hide usable entries. |
| P03 | Review a video or article elsewhere | Copy a video URL or open an article in the default browser. A successful handoff marks it seen. Failures are visible. Users may reverse the flag. |
| P04 | Organise sources and selected items | Assign multiple flat categories to either. Show an item only once per view even when both assignments match. Removing a category preserves content. |
| P05 | Build a searchable archive | Keep discovered metadata and URLs indefinitely by default. Search and filter retained items offline by source, category, type and status. Save and unsave independently of seen state. |
| P06 | Control what is retained | On unsubscribe offer keep history, delete history with a saved-item warning, or cancel. Keeping history stops polling. |
| P07 | Refresh without losing access to the archive | Refresh on startup, manually and periodically while open. Start with three concurrent refreshes. Slow down repeated failures per source and offer Retry now. Closing exits completely. |
| P08 | Control remote images | Fetch visible thumbnails on demand, cache locally and allow disabling. Content remains usable without images. |
| P09 | Move or recover a profile | Export one unencrypted backup with a privacy warning. Restore offline, including categories and item flags. Reject broken backups without losing the current profile. |

## Constraints and release criteria

- Rust core, Tauri desktop integration, Svelte with TypeScript and local SQLite. Keep provider-specific behaviour behind built-in adapters. Production dependency approval follows C24.
- Display local data independently of refresh completion. Keep keyboard navigation usable during slow or failed requests. Show safe, actionable errors. No telemetry.
- YouTube Atom feeds expose a moving window. The archive covers observed entries only. Gaps are possible while the application is closed. Search does not cover a channel's entire catalogue. Shorts may appear.
- Demonstrate these workflows on a clean Kubuntu installation, including an offline restart and a fresh-profile restore. Pass the provider extension rehearsal and record performance on documented hardware. Resolve provider distribution terms, dependency notices, MIT attribution and release approval before publishing V1.

## Later work

Defer nested categories, automatic classification, other public platforms, the YouTube Data API, OAuth, Shorts filtering, playback, downloads, OPML, notifications, cloud synchronisation and background services. Timing, cache budgets and backup packaging remain engineering proposals under [the contracts](CONTRACTS.md).
