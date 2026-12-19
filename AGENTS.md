# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Tips

To clean up unused imports in rust code, you can generally just run `cargo fix`. No need to do it yourself! Then run `cargo fmt` afterwards to clean everything up. Make sure everything passes `cargo clippy`, it's very helpful! One important tip: you do not need to cd anywhere to use these commands. You can use them from the root of the project, because the root of the project defines a cargo workspace.

To make sure you can still make a release WASM build with LTO, run `CARGO_PROFILE_RELEASE_LTO=true cargo bridgerton web --package yap-frontend-rs --release --features local-backend` from the repo root. It wraps wasm-pack; `cargo bridgerton swift --package yap-ios-host --out-dir yap-ios/Generated/Bindings` is the Swift counterpart.

Whenever possible, I want you to use `cargo fix`, `cargo clippy --fix`, and `cargo fmt`.

## Project Architecture

Yap.Town is a language learning application with a Rust-based backend and React frontend architecture:

### Core Components

- **yap-frontend-rs**: WASM module built with Rust providing core language learning logic, spaced repetition (FSRS), and offline data storage via OPFS
- **yap-frontend**: React/TypeScript frontend using Vite, with Tailwind CSS and Radix UI components
- **yap-ios**: Native SwiftUI app, bridged to the same Rust core through the `bridgerton` crate
- **yap-frontend-reducers**: Pure per-challenge state machines (state + events → new state + effects-as-data, plus a `view(state)` function) shared by both frontends and, eventually, the MCP widget
- **generate-data**: Rust binary that extracts sentences from Anki decks and generates dictionary data using Python NLP
- **language-utils**: Shared Rust library containing language processing types and utilities
- **libraries/movie-subtitles**: Movie subtitle text handling — raw SRTs as source of truth, lossy cleaning at load time, CP1252 mojibake repair, and a word-correction overlay (`corrections/<code>.jsonl`, keyed by imdb + raw cleaned cue text, written by `subtitle-corpus word-check` and `subtitle-corpus proofread`) applied in memory by both the course and corpus loaders
- **libraries/opensubtitles-downloader**: Downloads course subtitles from OpenSubtitles
- **libraries/google-speech**: The one place Google speech APIs are called — Cloud Text-to-Speech, and a `GeminiClient` for native `generateContent` (Gemini TTS and any audio-in judging go through it)
- **libraries/audio-codec**: Provider-agnostic audio codecs and signal sanity checks
- **libraries/whisper**: Hosted Whisper transcription (Cloudflare Workers AI and Groq) shared by the backend's TTS verification gate and subtitle-corpus's sync; `libraries/phoneme-verify::wav2vec2` is the same for the Modal phoneme endpoint. Add new provider clients to these crates rather than beside a caller
- **libraries/subtitle-corpus**: Builds a correctly-synced subtitle per film in the movie library (inventory → disc extract/OCR → Whisper/VAD/text-to-text sync → transcription and clip verification), the substrate for cutting per-sentence clips
- **generate-dictionary-data**: Rust binary that reads `.rkyv` language pack archives and outputs structured JSON for the public dictionary site
- **static-site**: Astro static site generator that builds ~178k dictionary pages from the JSON data, using Tailwind CSS v4
- **yap-ai-backend**: Rust backend service for AI features (deployed on Fly.io)
- **modal-llm-server**: Python FastAPI service for LLM inference using Modal. (Not currently used.)
- **supabase/**: Database and authentication configuration

Cloudflare for hosting.

### Data Flow

1. Sentence corpora (movie subtitles, Tatoeba, books) are tokenized/lemmatized/dependency-parsed by lexide (a sibling repo: fine-tuned Gemma 3 1B doing structured linguistic analysis, one model for all course languages except zho-hant, served via Modal); multiword terms come from Wiktionary category listings and are processed through the same pipeline as sentences
2. Generated data is embedded into the WASM module as static assets
3. Frontend uses WASM module for offline-first language learning features
4. Supabase handles user authentication and event syncing
5. AI features are handled by separate backend services

### Public Dictionary Site

The public dictionary lives at `/d/` and is built as a static site that gets copied into the Vite frontend's `public/` directory. The pipeline:

1. **Rust** (`generate-dictionary-data`): Reads `.rkyv` language pack archives → outputs JSON to `static-site/src/data/`. Produces a lightweight index JSON per course (for listing pages) and individual per-page JSON files (with full sentence data including cross-linked glosses). Data is split this way because loading everything into one JSON would OOM Node during Astro build.
2. **Astro** (`static-site`): Reads the JSON and generates ~178k static HTML pages with Tailwind CSS v4 (`@tailwindcss/vite`). Output goes directly to `yap-frontend/public/d/` via Astro's `outDir` config.
3. **Vite**: A custom plugin (`dictionaryStaticPlugin` in `yap-frontend/vite.config.ts`) intercepts `/d/` routes before the SPA fallback, serving the pre-built static HTML instead.
4. **Cloudflare**: Serves the static dictionary pages alongside the SPA. The CI workflow builds dictionary data → Astro → then the Vite frontend.

Key details:
- Sentences are cross-linked: each gram in a sentence links to its dictionary page and includes a native-language gloss
- The Astro build needs `NODE_OPTIONS="--max-old-space-size=8192"` due to the volume of pages
- All generated data (`static-site/src/data/`, `yap-frontend/public/d/`) is gitignored
- Must run `cargo run --release --bin generate-dictionary-data` from the repo root (not from `static-site/`) since it looks for `.rkyv` files in `out/`

## Essential Commands

### Setup and Installation

```bash
# cmake is needed to build the g2p dependency (github.com/anchpop/g2p), which
# compiles our espeak-ng fork from source and embeds it — nothing else to
# install for phonemization. (Mac: `brew install cmake`; the nix shell has it.)
cmake --version

# Generate dictionary data from Anki decks
cargo run --bin generate-data

# Install the pinned CLI for web and iOS builds
cargo install-bridgerton

# Build WASM module (wraps wasm-pack)
CARGO_PROFILE_RELEASE_LTO=true cargo bridgerton web --package yap-frontend-rs --release

# Install frontend dependencies and build
cd yap-frontend && pnpm install && pnpm build
```

### Dictionary Site

```bash
# Generate dictionary JSON from language pack archives (run from repo root!)
cargo run --release --bin generate-dictionary-data

# Build static dictionary pages (outputs to yap-frontend/public/d/)
cd static-site && pnpm install && NODE_OPTIONS="--max-old-space-size=8192" npx astro build
```

### Development

```bash
# Frontend development server
cd yap-frontend && pnpm dev

# Frontend linting
cd yap-frontend && pnpm lint

# Frontend type checking
cd yap-frontend && tsc -b

# Build all Rust components
cargo build --release

# Test Rust components
cargo test

# Supabase local development
cd supabase && supabase start
```

### iOS app

`cargo xtask ios` builds the Rust libraries, Swift bindings and Xcode project
(`--simulator`, `--device UDID`, `--archive`; see `--help`). `cargo xtask smoke`
runs the native Swift integration test against the real French pack. The
simulator debug driver is documented on `DebugHarness` in
`yap-ios/Sources/App/DebugHarness.swift`.

### yap-mcp smoke tests

`yap-mcp/smoke/` holds end-to-end smoke scripts for the MCP server (see the
docstring in each for usage). `stdio_read.py` is safe against a real account;
the write-path and remote-OAuth scripts use the throwaway
`yap-mcp-test@popovit.ch` account (reset it with `setup_test_user.py`). Run
them after changing yap-mcp, the deck event flow, or the OAuth layer:

```bash
YAP_USER_EMAIL=you@example.com python3 yap-mcp/smoke/stdio_read.py target/debug/yap-mcp
python3 yap-mcp/smoke/remote_oauth.py target/debug/yap-mcp serve
```

The MCP Apps review widget lives in `yap-mcp/widget/` (Vite; build with
`pnpm install && pnpm build` there). It reuses yap-frontend components
verbatim via aliases — including the app's own `Flashcard` — so a change to
those components flows to the widget automatically. If you change AudioButton,
the ui/ primitives, `Flashcard`, or lib/pure.ts, run the widget's `pnpm check`
too. Any component reachable from the widget must stay free of WASM *value*
imports (`import type` is fine): the `wasm-guard` alias turns a stray value
import into a loud build failure, and `pnpm build` runs in CI, so this is
enforced mechanically — no human vigilance required.

### Key Technologies

- **Rust**: Core logic, WASM compilation, backend services
- **WASM-Pack**: For building Rust to WebAssembly
- **React 19 + TypeScript**: Frontend framework
- **Vite**: Frontend build tool and dev server
- **Tailwind CSS + Radix UI**: Styling and components
- **Supabase**: Database, auth, and real-time features
- **OPFS**: Browser-based persistent file storage for offline data
- **lexide**: NLP base layer for sentence analysis (POS, lemmas, dependencies) — fine-tuned Gemma 3 1B in a sibling repo, served via Modal
- **FSRS**: Spaced repetition algorithm implementation

### Two frontends, one source of truth

The web app and the iOS app must behave identically, so the rule for where code lives is: **if a difference between the platforms would be a bug, it goes in Rust.** That means state transitions and everything derived from state (labels, copy, tints, which options appear, whether a button is enabled), plus shared constants like the color palette (`yap-frontend-reducers/src/palette.rs`). Challenge logic lives in `yap-frontend-reducers` as reducers; deck-dependent screens get a view struct from `yap-frontend-rs/src/screens.rs`. What stays native is arrangement: layout, spacing, animation, platform controls, and platform-local state like focus and keyboard handling. Those may differ and often should. When you touch a challenge or screen on one platform, the change should usually be in Rust with both hosts picking it up; `cargo xtask parity` renders the captured fixtures side by side to check.

**When delegating a both-platforms change to subagents, use one subagent for the whole change — never a separate subagent per platform.** A big cause of web/iOS drift is splitting a single feature across two subagents (one for web, one for iOS): they make design and naming decisions independently and the two hosts diverge in ways that would be bugs. So a change that touches both platforms is one subagent's responsibility end to end, so a single mind makes the shared decisions (and lifts what it can into Rust). This does not apply to genuinely independent changes to a single tree — e.g. an iOS-only fix that aligns iOS to behavior web already has — which can run in parallel.

### Important Notes

- Language packs ship in two parts (`language-utils/src/language_pack.rs`): `language_data_core.rkyv` holds only what the placement test needs so it can run while the rest is still downloading; everything else goes in `language_data_sentences.rkyv` (or a new part). Both voice-actor MP3 audio and pronunciation-guide HE-AAC/M4A audio live in the sentences half; core-only pronunciation cards fall back to backend TTS without highlighting. Do not add a field to `LanguagePackCore` just because it is small.
- Multi-word grams are learned as chunks on purpose, including fully transparent ones like "I don't know". A fluent speaker has heard such a phrase so often that its meaning is cached as a unit; nobody composes it from the individual words. Learning the chunk and then meeting it inside longer sentences ("I don't know why you did that") builds fluid understanding much faster than never practising it as a unit. So don't filter out, hide, or silently credit multi-word grams just because their meaning follows from their parts. Also, phrasebook terms are matched to sentences by **lemma sequence** (contiguous or gapped; `generate-data/src/nlp.rs`), not by surface text. So a term can rarely appear literally yet still be attached to many sentences. "ça ira" (lemmas *ça aller*) also matches every "ça va", and "comme cela" matches every "comme ça" (ça's lemma is *cela*). Counting a multi-word gram's literal occurrences undercounts how often it's actually practised.
- Senses and readings are a hierarchy (`generate-data/src/readings.rs`): a **sense** is a meaning, and each sense has one or more **readings**, its pronunciations. "Tear" (rip) and "tear" (crying) are two senses, each with its own reading; "read" (now) and "read" (yesterday) can be one sense with two readings. Don't conflate the two levels or invent names like "reading-sense".
- The build process is complex and requires multiple tools: Rust, wasm-pack, uv (Python), and pnpm
- WASM module must be rebuilt after changes to `yap-frontend-rs`
- Sentence tokenization goes through lexide's Modal endpoint, which runs on paid servers. Unlike LLM calls (tysm caches every response by exact input), lexide has no request cache: the per-language `out/<lang>/*_tokenization.jsonl` files are the only record of its results. So any run that reads a copy of those files, writes them somewhere else (a scratch or temp directory) or is killed mid-stage pays lexide again for every sentence it re-tokenizes. Before running, restarting or isolating a stage that tokenizes, check that its new rows end up appended to the real `out/<lang>` files. In 2026-11 a sample run that worked on scratch copies re-tokenized the same 63k new film sentences three times.
- Frontend depends on the local WASM package at `../yap-frontend-rs/pkg`
- Use `uv` for Python dependency management in NLP components
- Use `pnpm` for JavaScript/TypeScript dependencies
- All target-language text in yap-frontend should use the TargetLanguage component 
- The privacy policy at `yap-frontend/src/pages/privacy.tsx` (yap.town/privacy) must stay accurate: whenever a change is privacy-affecting — a new third-party service, new data collected or stored, telemetry changes, a new place user content is sent — update the policy (and its effective date) in the same PR.
- For spacing between siblings in yap-frontend, prefer parent-driven spacing — Tailwind `gap-*` on a flex/grid parent (e.g. the Card component's gap) or a `space-y-*` wrapper — over per-child margins. Keep spacing uniform at the container level.
- Whenever you change a TTS voice or model (e.g. `GEMINI_TTS_MODEL`, a Cloud TTS voice, a new provider), check the output by hand before shipping: synthesize a single word and a sentence in a few course languages, and confirm the clip durations are plausible and a Whisper transcript contains only the requested words. Also listen to at least one clip. Model upgrades change behavior silently. In 2026-09 `gemini-3.8-flash-tts` started reading our direction line aloud and returning WAV instead of raw PCM, which played as static. The automated Whisper gate missed it because it skips most languages and exact-matches only multi-word text, and unit tests can't catch it either.
- Events are append-only and immutable. Once an event has been written to Supabase (the `events` table) it must never be mutated, upserted, or deleted — other devices have already synced it, and the deck is the fold of an immutable event log. To "change" something, append a new event; never rewrite history. This means: no `Prefer: resolution=merge-duplicates`/upsert on the events endpoint, no editing a row's payload, no reusing a `within_device_events_index`. Idempotency and dedup must be achieved *before* an event is written (e.g. an idempotency token in the MCP server, or the local event store's own dedup), not by editing what's already stored.

Final most important note: We do not have to worry about backwards compatibility with respect to our API. We mostly only have to worry about it for our events, in yap-frontend-rs/src/deck_event, as those types are serialized to disk. We do not worry about it with our API. Rust functions, traits, structs... except for those implicated by yap-frontend-rs/src/deck_event, do not worry! All the code is here, it's basically a monorepo, so we can always fix all the breakage and that's always better than leaving scar tissue from old code. If that makes sense to you, please start conversations by saying "I will maintain backwards compatibility with regards to our structs that get serialized, but make all the changes necessary across the codebase to write clean and minimal code without worrying about backwards compatibility in our internal APIs."
