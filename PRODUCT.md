# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Primary users are people who want to download audio (and occasionally video) from YouTube / YouTube Music and get it back with properly leveled, consistent loudness — instead of manually juggling yt-dlp, ffmpeg, and aria2c on the command line. The app is authored by a solo developer for personal use first, but is explicitly intended to be installed and used by other people too (confirmed: not personal-only). Users are comfortable installing a desktop app and providing sidecar binaries, but are not necessarily developers — the interface should not assume CLI literacy.

## Product Purpose

Amphion is a native desktop app (Tauri v2 + Rust backend, React/TypeScript webview) that downloads media from YouTube/YouTube Music links or playlists, transcodes it to a chosen audio/video format, and normalizes loudness (EBU R128 `loudnorm` or fixed gain), embedding cover art and metadata automatically. It also includes a separate batch tool to analyze and normalize the volume of audio files the user already has locally. Success is: paste a link (or point at local files), get back correctly named, correctly leveled, correctly tagged output — fast — without hand-running multiple CLI tools.

## Positioning

Most "YouTube downloader" tools stop at grabbing a file. Amphion's mechanism is the combination: aria2c-accelerated multi-connection downloading, genuine EBU R128 loudness measurement/normalization (not a volume slider guess), and automatic metadata/cover embedding with templated filenames — for both freshly downloaded tracks and a user's existing local library — bundled into one lightweight native app instead of a script. Recent work (this session) further decouples network (download) and CPU (conversion) concurrency so throughput isn't bottlenecked by one blocking the other, and replaces simulated/jumpy progress with real per-stage progress from the underlying tools.

## Operating Context

Runs as a real desktop app window, not a browser tab: Tauri v2 owns the OS process, with a custom title bar the app already implements itself (native window drag region, custom minimize/maximize/close controls — see `BarraSuperior.tsx` and `controle_janela.rs`). Ships with portable sidecar binaries (`yt-dlp`, `ffmpeg`, `aria2c`) in `src-tauri/binaries/`, falling back to `PATH` if absent.

Cross-platform target: **Linux and Windows are equally important** (confirmed) — the app must feel like a native desktop utility on both without leaning on one OS's specific idiom (not GNOME/Adwaita-only, not Fluent/WinUI-only). A build target for Windows (`build:windows`, cross-compiled via `x86_64-pc-windows-gnu`) already exists alongside the Linux dev environment.

All UI copy is in Brazilian Portuguese. Core workflows:
- Paste a single video URL or a full playlist URL → review/select tracks → download, convert, and normalize as a queue, with live per-item and aggregate progress (real-time typed pipeline stages: queued → connecting → downloading → converting/normalizing → finalizing → done/error/cancelled).
- Separately, point at local audio files → measure acoustic metrics (LUFS, true peak, dynamic range) → normalize in batch.
- Persisted settings (destination folder, output format, normalization target, connection/concurrency limits, filename template) stored in the OS app-data directory.

## Capabilities and Constraints

- Download engine: yt-dlp using aria2c as external downloader, configurable connections-per-track and simultaneous-downloads; conversion concurrency is now independently configurable (CPU-bound, separate from network concurrency).
- Output formats: MP3, M4A, FLAC, WAV, MP4 (video+audio).
- Normalization: EBU R128 loudnorm (configurable LUFS target) or fixed dB gain, or disabled.
- Metadata/cover embedding, customizable filename template (`{indice} {canal} {titulo} {playlist}`).
- Real-time typed progress events drive a per-item visual stage pipeline (implemented this session) plus an aggregate queue summary.
- Individual item cancel/retry, whole-queue pause/resume/cancel, automatic retry (3 attempts) on failure.
- Separate local-file batch normalizer with a diagnostics table (per-file acoustic metrics) and its own progress/status model.
- No dark mode implemented yet — open, to be decided as part of visual-world work rather than assumed here.
- No formal onboarding, first-run tutorial, or marketing surface exists yet, even though the app is now meant to reach other installers — this is a known gap, not yet a commitment either way.

## Brand Commitments

App/package name: **Amphion** (`Cargo.toml`, `package.json`). README currently titles it "YouTube Downloader & Audio Normalizer" as a description, not a product name. Existing asset: `app-icon.png` (repo root and `src/assets/`). No documented voice, color, or typography commitments exist yet — open for visual-world decisions.

## Evidence on Hand

- `app-icon.png` — the only existing brand asset.
- No testimonials, case studies, analytics, press, or user research exist. This is a real, currently-used personal tool (not a demo/mock project) about to be shared with others — future work must not fabricate social proof, metrics, or customer quotes it doesn't have.

## Product Principles

1. **Speed is a feature, not an afterthought.** Network (download) and CPU (conversion/normalization) work run in genuine, independent parallelism — the tool should be faster than manually chaining yt-dlp/ffmpeg by hand, not just prettier.
2. **Progress must be honest.** Every percentage, stage, and status shown to the user reflects real backend state from the underlying tools — never a simulated or jumpy fake progress bar.
3. **Feels like a desktop tool you keep open, not a web dashboard you visit.** Native window chrome, information density, and interaction patterns should read as a lightweight OS utility, believable on both Linux and Windows, not as a SaaS/marketing web app rendered in a frame.
4. **Audio science should be correct, not approximate.** Loudness normalization uses real EBU R128 measurement; metadata and cover embedding must be accurate, not best-effort.
5. **Low friction for the core workflow, even for non-developer installers.** Paste a link (or point at local files), pick tracks, go — setup and daily use should not assume the user is comfortable with a terminal, now that the app is meant for others to install too.
