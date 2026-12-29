# Upgrade 2026-12: from prototype to a finished look and feel

The measure is the game's own title painting: black-bronze gothic ruins, wet flagstones, fire bowls, blue night fog.
What the player sees and what the rules do must be the same thing. The game layer is written anew in `src/`.

## Stage 1: the rules, and chapter I as a place
**Goal**: The whole of chapter I can be played: land, camp, road, crossing, three seals, round door, nave, Malrec, the way out; four classes with skills, runes, talents and loot; death and coming back.
**Success Criteria**: Terrain with height and blended ground; kit-built ruins; walls, rubble, water and pits block exactly where they are drawn; strikes land at the contact frame of the clip; enemies surround instead of stacking; W is up on the screen; frames hold beside the title painting.
**Tests**: drawn outline of every kit piece equals its blocked cells; sight, path and slide on the grid; contact times from the clips; pack spacing; the story's trial from the camp to the end; every wish of the interface.
**Status**: In Progress (everything stands; light on figures and walls to be judged once more)

## Stage 2: one interface, and sound
**Goal**: HUD, inventory, talents and skills, journal, map, dialogue, shop, menus and result pages in one bronze style, scaled to the window, with icons and tooltips; a phone layout for touch. Sounds for every blow, step, place and page, and music.
**Success Criteria**: No text under 12 px at 1280x720 or 11 px on a phone; no overlap at 1920x1080, 1280x720, 844x390 and 390x844; one language at a time; loudness and spectra checked.
**Tests**: layout tests over the four sizes; captures of every panel and state; every sound of the table exists.
**Status**: In Progress (sound and music done; the pages are being made on `upgrade/2026-12-ui`)

## Stage 3: chapter II and the wilderness
**Goal**: The Hollow Bastion from the same kit with its own light, enemies and two bosses; set pieces and packs in the wild land around both maps.
**Success Criteria**: Every objective text names something that stands there; every anchor is reachable; every enemy has its own tell; no stand-in figures left.
**Tests**: the story's trial for chapter II; each figure has the clips its rules use; asset manifest.
**Status**: In Progress (figures done; the place is being made on `upgrade/2026-12-bastion`)

## Stage 4: balance, speed, web
**Goal**: Two chapters that grow in difficulty and reward for all four classes; measured frame times; a working web build; documents that describe the new game.
**Success Criteria**: Headless runs for four classes over several seeds inside the target curve; web build starts and plays.
**Tests**: balance runs with the curve as thresholds; repository gate; web build.
**Status**: In Progress (balance on `upgrade/2026-12-balance`; the web side is written, not yet built)

## Stage 5: outside review and second pass
**Goal**: A reviewer who has not seen the work plays and judges it; everything they find is worked through.
**Success Criteria**: Each finding is fixed with evidence or listed as open with its reason.
**Tests**: new recordings of every place and state against the first ones.
**Status**: Not Started
