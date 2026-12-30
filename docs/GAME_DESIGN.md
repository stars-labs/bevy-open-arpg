# Game design

What the game wants to be, how its parts serve that, and where each part is written down. Numbers are not repeated here: they live in `assets/data/*.ron`.

## In one paragraph

One hero, two chapters, 20 to 40 minutes: a lone warden of a burnt country goes from a camp fire to the altar under the ash gate, and from a drowned shore to the bell tower of a hollow fortress. It is played from above, with few buttons that each do much, against packs that surround, shoot, charge and call. Every fight is short and readable, every level gives something to choose, and what is found changes how the hero fights and looks.

## Three promises

1. **What you see is what happens.** A blow lands when the blade arrives, in the shape its trail draws. A red mark on the ground is exactly where it will hurt: whose feet stand outside is safe. A wall that is drawn stops a foot and an arrow, water stops a foot only. Nobody begins an attack from outside the picture.
2. **A choice shows in the next fight.** Skills, runes, talents and legendary things change shapes, numbers of shots, trails and rhythm, not only sums.
3. **No filler.** Nothing to collect by the dozen, no daily tasks, no currencies beside gold. Side ways lead to something seen from afar: a chest, a shrine, a page of the tale, a rift.

## Heroes

Four classes, seven skills each (two movements, two for an area, two finishers, one great skill), of which four are on the keys; two runes for every skill, of which one is worn; three branches of five talents whose fifth is a crown, and only one crown is worn.

| Class | Weapon | What it plays like |
| --- | --- | --- |
| Ashbound Warden | greatsword | goes in, breaks the ranks, knocks down what staggers, is hard to stop while striking |
| Boneshot Stalker | bow | keeps moving, lines them up, bursts what is alone |
| Embercaller | staff | paints the ground with fire and frost, explodes what burns, is thin |
| Soulbinder | staff | commands a warden of souls, trades places with it, pays with it |

Evading has two charges and passes through blows. Four flasks: a well fills them, and every enemy that falls gives back a little of one. `src/hero/`, `classes.ron`, `talents.ron`, `companions.ron`.

## Enemies

A pack has roles, not only numbers: fighters that hold the front in a ring of places instead of a clump, prowlers that circle, shooters that keep a line, heavies with a long wind-up that breaks a careless hero. Champions and elites carry one or two curses that can be read from their light and answered by moving. Bosses have three phases, each with a new pattern, and lines of their own. Only so many attack at once; the rest wait where they can be seen. Whoever has met the hero listens from then on and comes round the corner, and those who were called into a fight fall with the one who called them, so that the last guard of a seal does not have to be searched for. `src/foe/`, `foes.ron`.

## Things

Seven places on the body. Plain, magic, rare and legendary things; a legendary carries a rule of its own. A weapon, helm, armour, bracers and boots that are worn are seen on the hero, and legendary armour has a shape of its own. Plain things stop falling when they no longer matter, long luck is evened out, and the first thing of a boss is at least rare. A merchant in each chapter buys, sells and tempers. `src/loot/`, `loot.ron`.

## The chapters

The steps, words and packs of both are in `chapters.ron`, the places in `tools/world/`.

- **The Ashen Reliquary.** The camp of Steward Edda, the road, the Saint's Crossing; from there the old roads beyond the walls to two lost patrols, and three seals in the order the player likes (ossuary, chapel, cloister with Vhal, Seal Warden); then the round door, the nave and the altar of Malrec, Keeper of Ash. Ember orange in a steel-blue night.
- **The Hollow Bastion.** A drowned shore, causeway, bell gate and court; the choir; the two halves of the bell hammer in the vault and on the rampart; the great bell and Vesper, Bell Warden; the bridge, the font of souls and Nyxara, the Hollow Matron. Teal light and candle gold.

Around both lies a wilderness without an edge. Old roads with lanterns lead out of the map and join chapels, towers, graves, circles and gates, each with a pack and sometimes a chest. The same place looks the same whenever one comes back. `src/world/{land,road,sites}.rs`, `sites.ron`.

The tale is told while walking: people and enemies speak in lines below the picture, pages are found on the way, and the journal keeps both. Nothing has to be read to go on.

## Failing and saving

Whoever falls rises at the last place of rest; what was killed stays dead, and a boss has to be called again, but half of what it lost in the last fight stays lost: nobody runs against the same wall for ever. The game saves by itself, one hero for each class. `src/record.rs`.

## The picture

One idea leads all: the game looks like its own title painting. Monumental black ruins, wet stone that mirrors fire bowls, hooded saints, deep blue mist. Figures are lighter than the ground and carry a cold rim from the moon behind the scene; warm light belongs to people, danger is red, souls are teal, gold is a reward. Walls, trees and rocks that hide the hero or a boss sink away to a low foot, closed above, with all that hangs on them, and come back behind them; before a boss the camera steps back until both stand on the clear part of the picture. Every place has light of its own colour: `moods.ron`. In a fight the middle of the screen belongs to danger: titles and talk wait, numbers and what the hero's own blows leave behind stay below the marks of enemies. `docs/BALANCE.md` holds the numbers the game aims at, `docs/UI_STYLE.md` the look of the interface.
