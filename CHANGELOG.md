# Changelog

## Unreleased

### Pages and first steps, after the first play test
- An open page follows what it shows: a thing that is put on changes the numbers and the figure at once, and another language is read at once.
- The first steps are told in a few words and signs, in the camp, in the first fight and when life is low, each until it has been done once. Flasks and dodges carry the letters of their keys, and the options list everything a hand can do, with keys or with fingers.
- Labels fit their frames on phones in both languages; values have the same meaning in both.
- A card says first what a thing would change for the hero, then what it is. The card of a final talent tells that only one of the three can be learned.
- A list that goes on fades at its end and shows an arrow. On a phone that lies, what can be done with a thing stands beside its card.
- A page that is read again in the journal lies on its paper whole. On a phone a new level is told when an open page has been put away.
- Words fill their lines evenly, so that none stands alone on the last one.
- On an upright phone there is ground behind the whole hero page, and the chosen hero steps out of the dark.
- The experience bar on the hero page fills. A goal beyond the drawn land is held at the edge of the map by an arrow that points there.
- In a fight whoever speaks, and the notice of a new level, keep out of the way; the seconds on a skill stand in its middle and never say 0.0; what is lacking is called by its name in each class.
- The panel on the page of the skills speaks about the skill the pointer rests on, instead of a card that covers the talents.

### The game anew
The rules, places, figures, fights, interface and sounds were made again from the ground up. Old saves do not load.

- Places: both chapters are laid out by hand from one kit of some 300 pieces: a burned abbey above a gorge and a drowned fortress with its bell tower. Ground with height, wet flagstones that mirror fire, flames in tongues, mist in layers, a moon that gives every figure an edge. Walls stop feet, sight and arrows exactly where they are drawn, water stops feet only. Every place has light of its own colour. What hides the hero or a boss, walls and trees alike, sinks away to a low foot with all that hangs on it, and comes back behind them; a fire in front of the hero goes down to its embers.
- Wilderness: old roads with lanterns lead out of the map to chapels, towers, graves, colonnades, stone circles and gates, each with a pack and sometimes a chest. A place looks the same whenever one comes back.
- Figures: 23 modelled people and creatures on one skeleton, walking without sliding, with wind-up, blow and recovery, reactions and falls; weapons, helms, shoulders, bracers and boots that are worn are seen and fitted to each hero, and legendary armour has a shape of its own; cloaks are cloth.
- Fights: a blow lands when the blade arrives, in the shape its trail draws; every danger on the ground is marked exactly and hurts only whose feet stand in it; nobody attacks from outside the picture; packs surround instead of standing in one spot, and whoever has met you once listens and comes round the corner, but the first packs of the tale wait for one another; champions and elites carry curses one can read; those who are called fall with the one who called them; bosses have three phases, and the camera keeps both of you on the clear part of the picture.
- Heroes: seven skills for each of the four classes, two runes for every skill, three branches of talents with a crown each; dodging has two charges.
- Things: seven places on the body, legendary things with rules of their own, tempering and trade with a merchant in each chapter. What falls where nobody can go comes to you.
- Ways: a click leads round walls, stones, people and foes to a place, a person, a thing on the ground or a foe; the whole visible figure counts, and so does a click shorter than a frame. On a phone a tap on the world is such a click.
- Signs: the ground breaks open and glows where the dead will come out after a seal is taken, before they do; the announced leaps and charges of a pack come one after the other.
- Tale: the way leads through every part of both chapters and out into the wilderness; people and enemies speak while the game goes on, each with a painted face; pages are found on the way and kept in the journal.
- Sound: 200 sounds and seven pieces of music, made from recordings and own synthesis; the choir is VocalSet by Wilkins, Seetharaman, Wahl and Pardo, CC BY 4.0, changed.
- Told once: the name of a place comes at the first visit and after a long time away, never in a fight; a well says that it is lit for travel and keeps its glow; a rift says what to do in the time it stays open; Escape puts an open page away before it stops the game.
- Interface: one style in bronze and glass, with pictures instead of words and an explanation for everything one can point at; layouts for phones in both directions; the title and the choice of a hero also obey the arrow keys and Enter; Simplified Chinese and English.

### Web
- The title starts after about 17 MB; the pack of the chapters, about 36 MB, follows by itself while the title and the choice of a hero stand there, shown in megabytes, kept for the next visit and playable offline. The world is made ready behind the title as well.
- The button of the first page says who goes on, with their level.
- Models, figures and fonts travel compressed.
- The language can be changed before the engine loads; the page says how much is fetched before and how much behind the title, has a home-screen icon and opens full screen.
- Failed downloads are reported instead of an incomplete scene.

### Releases
- Desktop programs are built for speed, the web program for size.
- A downloaded desktop release finds its files beside the program.
- GitHub release attachment parity fixed: `release-asset-manifest.csv` is now attached to every GitHub release with web builds, matching the published release manifest and Bevy-style reproducibility expectations.
- GitHub release workflow behavior refined for Bevy-like preview handling:
  - `generate_release_notes` now runs only for versioned tag releases, avoiding noisy/redundant generation on `web-latest` preview runs.
- GitHub release pipeline hardened for publish parity with Bevy-style flow:
  - tag creation now prefers GPG-signed annotated tags when available and falls back to normal annotated tags when no signing key is configured.
  - release-trigger workflow concurrency is now scoped by workflow/ref to prevent unrelated runs from canceling each other.
  - release publishing now fails fast when expected `web-latest` or tagged artifacts are missing, mirroring Bevy's strict attachment contract for reproducible releases.
  - added commit-pinned `actions/configure-pages@v6` in the Pages deploy stage to match GitHub's standard publish flow.
  - publish helper documentation expanded with versioned release and verification workflow.
- Release package contents now include `LICENSE` in native artifacts so legal metadata travels with published binaries.
- Fixed preview publication being skipped when the native matrix is intentionally skipped, and made the rolling `web-latest` tag follow the commit that actually produced the web bundle.
- Native release archives now include the complete `assets/` runtime tree and a platform-named root directory, so downloaded builds can load models, audio, and tuning data.
- Release manifests now use a valid detached SHA-256 instead of attempting to hash themselves, and release payloads receive GitHub build-provenance attestations.
- Web bundle checksum files now store a portable artifact basename and are verified during packaging, so `sha256sum -c web-dist.zip.sha256` works after a normal Release download.
- GitHub Actions now use commit-pinned current action releases and job-level least-privilege permissions.
- GitHub Pages now uses the Actions publishing source with protected `main` and `v*` deployment rules, plus an explicit workflow preflight that rejects legacy branch publishing.
- `scripts/build_web.sh` was cleaned up to satisfy shellcheck style checks used in CI.
- CI release workflow now supports Merge Queue (`merge_group`) validation for PR merge-path checks and only cancels in-progress CI runs for PR/merge-queue events; checkout steps now use `persist-credentials: false` to align with Bevy security defaults.

## [0.1.0] - 2026-07-24


### Added
- Initial playable vertical slice with chapter system, enemy encounters, loot, run progression, UI, and combat feedback.
- Headless-smoke and native/web publish scripts for CI and GitHub Releases.
- Explicit Bevy 0.19 feature profile with desktop-native and web-native split and startup feature audit.
- Repository-level publishing metadata and docs for GitHub workflows, releases, and contribution flow.

### Changed
- Reworked startup diagnostics and startup-path handling so popup mode is explicit and logged.

### Fixed
- Addressed previous release metadata gaps and tightened `vX.Y.Z` tag validation for release automation.
