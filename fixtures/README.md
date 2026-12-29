# Screen parity fixtures

Every `fixtures/*/*.json` is a Rust `Fixture`, an adjacent-tagged envelope:

```json
{ "screen": "Review", "view": { "...": "the screen's Rust snapshot" } }
```

`screen` is `Review`, `Home`, `Stats`, `Due`, `YourCards`, or `AssumedKnown`; `view` is respectively
`ReviewScreenView`, `HomeScreenView`, `StatsScreenView`, `DueWordsScreenView`, `YourCardsScreenView`, or `AssumedKnownScreenView`. Directory names organize captures, not dispatch. Discovery
visits every immediate fixture subdirectory; names must be unique across them.
All captures are real (no synthetic data): `home/`, `stats/`, and
`due/` now hold live snapshots alongside `challenges/` and `screens/`. Two
exceptions: `words/` was rendered from the real French pack with a test
deck (a placement test plus eight added cards), and `stats-overview`'s
`your_cards` and `assumed_known` counts were filled in by hand when those
fields were added.

The current `challenges/*.json` and `screens/*.json` are real Review screens
captured from the throwaway test account. Their view contains target language,
progress, review/card counts, connectivity, engagement eligibility, and an adjacent-tagged `step`
(`type` plus `view`). The step is `PlacementTest`, `ReviewPlan`, `SetDisplayName`,
`Accomplishment`, `Challenge`, or `Idle`, in that priority order. Both hosts render
the same screen component for live snapshots and fixtures. Challenge captures include optional live
reducer state for dictation and translation. Typed-but-unsubmitted answers live in
an optional `draft` on the challenge view: `{ "type": "Translation", "text": "…" }`
or `{ "type": "Transcription", "inputs": [{ "index": 1, "text": "…" }] }`.
Live review views omit `draft`; hosts own text until Submit. Screen captures contain the entire
Rust view, including preview cards, progress, copy, and button events. They are
intentional test inputs: commit them, not generated bindings or screenshots.

Review-screen coverage: French caught-up, review-plan, and goal-reached
(`accomplishment`) views, Italian first-run, and German needs-more-cards.
`translation-ruby` and `dictation-ruby` are graded Japanese challenges, the
moment readings (ruby) appear over the sentence.
`translation-tapped` is `translation-empty` after tapping "C'est", which opens
its definition directly under the sentence.
Audio-pending variants are supported but do not yet have a live capture.

Home-screen coverage (`home/`): `home-cards-ready` (Up Next previewing a due
challenge, French), plus the three idle states mirroring the Review idle trio —
`home-first-run` (Italian), `home-needs-more-cards` (German), and
`home-all-caught-up` (French).

## Capture on iOS

Build with `cargo xtask ios --debug --simulator <UDID>`, then launch:

```sh
xcrun simctl launch --terminate-running-process <UDID> town.yap.ios \
  --test-credentials yap-mcp-test@popovit.ch yap-mcp-smoke-test-pw-1 --test-driver
CONTAINER=$(xcrun simctl get_app_container <UDID> town.yap.ios data)
printf 'dump-fixture my-name' > "$CONTAINER/tmp/yap-command"
```

`dump-fixture` captures the active Home, Stats, Due, or Review screen.
Use `tab home`, `tab stats`, `tab due`, or `tab review` first.
Review captures include the visible challenge, idle screen, review plan (including
an expanded "Study more" plan), or accomplishment. Wait for `fixture written` in
`$CONTAINER/tmp/yap-test.log`, then copy `$CONTAINER/tmp/fixtures/my-name.json`
unchanged into the appropriate directory. Re-query the container after installing
a new build; its path can change.

Use `status` to inspect the current screen, due counts, and today's goal progress.
Use `reveal` / `grade` (or `grade-again`), `type-reference` / `submit` / `continue`,
`dismiss-step`, `add`, `add-listening`, and `add-pronunciation` to reach screens.
On Home, `goal 0` selects the smallest daily goal (it does not retroactively
award a goal already passed), `curriculum N` picks the Nth category in the
curriculum menu, and `browse` opens the curriculum browser, where `browse-tab N`
and `browse-pick N` choose a tab and an item. `switch-course`, `status`, then `choose N` selects another course.
The test deck rarely schedules translation; `force-translation` poses one,
then `type`, `type-reference`, `submit`, and `continue` drive it.
Send commands separately, at least 1.5 seconds apart, and wait for grading or
new status output before advancing. Only use `yap-mcp-test@popovit.ch`; normal
driver reviews append real, immutable events to that test account.

## Render

- **Web:** build WASM with
  `CARGO_PROFILE_RELEASE_LTO=true cargo xtask bridgerton web --package yap-frontend-rs --release`,
  then `cd yap-frontend && pnpm dev`. Select French and open `/fixture/<name>`.
  The route and `/__fixtures/index.json` exist only in development. TypeScript
  parses the fixture directly; production WASM does not include the fixture JSON
  codec. Screen text and data
  come from the capture, not the seeded web deck, including the target language.
- **iOS:** launch the debug app with test credentials and
  `--fixture <absolute-path-to-json>`. The driver logs `fixture rendered <name>`.
  Screen actions are no-ops, and challenge fixtures cannot append review events
  or overwrite normal pending-review storage. iOS enables Rust's `fixtures`
  feature for `parse_fixture` / `fixture_json`; the transparent view
  types (including `Fixture`) are always available. Fixture rendering still uses
  each screen's live app shell; Home stays at the navigation root.

Injected Home/Stats/Due screens are inert and cannot append deck events. The
curriculum browser's movie and Pimsleur lists come from the live deck, not from
`HomeScreenView`, so they are **not** captured coverage. Existing app-level auth
and synchronization still run; fixture mode is not an offline sandbox.

## Side-by-side screenshots

From the repo root (requires pnpm dependencies, Xcode, and the
simulator):

```sh
(cd yap-frontend && pnpm exec playwright install chromium)
cargo xtask parity --out /tmp/parity
cargo xtask parity --out /tmp/parity-screens \
  --only idle,accomplishment --no-build
open /tmp/parity/index.html
```

The task discovers every immediate fixture subdirectory, builds WASM and iOS, installs the iOS app,
runs Playwright, and writes `<name>-web.png`, `<name>-ios.png`, and `index.html`. Options: `--only`
(comma-separated names/prefixes), `--web-only`, `--ios-only`, `--no-build`,
`--simulator <UDID>`, and `--email` (restricted to the throwaway test account).
`--no-build` skips both WASM and iOS builds. Names must be unique across all fixture directories.

These are visual comparisons, not pixel-equality assertions. Platform-local
pickers, posters, acknowledgements, confetti, engagement prompts, chrome, and
keyboards can differ. Relative due dates also advance with the clock.
