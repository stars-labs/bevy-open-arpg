#!/usr/bin/env python3
"""The pictures of the interface that are painted by a model (FLUX.2 klein 4B, Apache-2.0).

    python3 tools/ui/paint.py <painter> <out dir> [name or group ...]

Asks the painter (`<painter> klein <out.png> <WxH> <seed> <prompt>`) for every picture that
is not there yet. Groups: signs, skills, faces, places, paper. What comes out is raw
material: `icons.py` and `pictures.py` cut it and bring it into the game.
"""

import subprocess
import sys
from pathlib import Path

SIGN = (
    "Black and white linocut stencil icon: {}. One single bold white shape on a solid pure black background, thick simple forms, "
    "only a few interior cut lines, medieval heraldic emblem style, perfectly centred, fills most of the square. "
    "No grey tones, no shading, no frame, no circle around it, no ground shadow, no text, no letters."
)

# What a talent means, drawn as one thing.
TALENTS = {
    "heavy_edge": "a broad heavy greatsword standing upright, point down",
    "battle_eye": "a fierce staring eye with a small upright sword as its pupil",
    "unending_fury": "the head of a roaring lion in profile with a mane of flames",
    "iron_bones": "a human ribcage with spine, front view",
    "earthshaker": "a clenched armoured fist striking down on the ground, short cracks spreading below it",
    "stand_fast": "a tall rectangular tower shield planted in the ground, front view",
    "long_breath": "a curved ox horn for blowing with a wide open end at the right and a carrying strap, side view",
    "shelter": "a small gothic house-shaped reliquary with a steep roof and one arched door",
    "hot_blood": "a large drop of blood with a flame cut out of its middle",
    "scorched_earth": "three separate flames rising from one flat ground line",
    "momentum": "a wooden cart wheel with eight spokes seen from the front, long flames streaming away from its rim to the left",
    "trail_of_fire": "a medieval pointed leather boot in profile stepping to the right, a row of three flames burning on the ground behind it",
    "saints_fire": "a raised open hand with a flame burning on the palm and a thin halo behind the fingers",
    "hunters_eye": "the head of a hawk in profile, looking right",
    "heavy_string": "a fully drawn recurve bow with one arrow on the string, pointing up",
    "vital_spot": "a heart pierced by one arrow diagonally",
    "splinters": "a bone bursting into many sharp splinters",
    "last_arrow": "one long arrow pointing straight down into the top of a skull",
    "light_feet": "a medieval soft leather ankle boot in profile with one large bird wing growing from its heel",
    "parting_shot": "three arrows fanning out upwards from one point",
    "quick_string": "two arrows flying side by side to the right with short speed lines",
    "at_your_heels": "the head of a snarling wolf, front view",
    "winter_shade": "a hooded cloaked figure without a face, a snowflake cut out of the chest",
    "bonewright": "two crossed long bones",
    "endless_rain": "five arrows falling straight down at different heights",
    "rising_malice": "a cobra rearing up with spread hood, front view",
    "thirteen": "seven arrows bound together at the bottom and spread out upwards like a fan, clear black gaps between them",
    "thunder_feather": "a large feather with a zigzag lightning bolt cut through it",
    "kindled": "a heart with a tall flame rising from its top",
    "lingering": "an iron fire bowl on three legs filled with glowing coals, a wisp of smoke above",
    "white_heat": "a sun disc with alternating straight and wavy rays",
    "fire_rain": "three burning meteors falling diagonally to the lower left",
    "third_flame": "a three-armed candelabrum with three burning candles",
    "frost_coat": "a wide hooded cloak spread open seen from the front, a thick fur collar, a row of long icicles hanging from its hem",
    "ice_field": "a cluster of tall pointed ice crystals growing from the ground",
    "cool_head": "a calm serene human mask with closed eyes, front view",
    "permafrost": "one large ornate six-armed snowflake",
    "shatter": "a hexagonal ice crystal broken into five pieces that drift apart",
    "draw_power": "an open hand seen from the front with a spiral cut into the palm",
    "trident": "a three-pronged trident standing upright",
    "grimoire": "a closed thick spell book with a metal clasp and an eye on its cover",
    "wall_of_flame": "a wall of five tall flames side by side",
    "echoing_chant": "a human skull in profile facing right with open jaws, three growing curved sound waves in front of its mouth",
    "deeper_bond": "two large interlocked rings",
    "crushing_leap": "an armoured medieval boot stamping down on the ground, cracks spreading from under its heel",
    "restless": "a ghostly flame with two hollow eyes and a curling tail",
    "unchained": "a chain torn apart in the middle, two broken links flying off",
    "soul_hunger": "a skull in profile with wide open jaws swallowing a small flame",
    "far_call": "an old hand lantern with a flame inside",
    "stillness": "one closed eye with long lashes",
    "standing_guard": "a pointed kite shield with a skull on it",
    "soul_double": "two skulls in profile joined at the back of the head, looking in opposite directions",
    "murmur": "a small medieval harp",
    "resonance": "a hand bell with two curved sound lines at each side",
    "hymn": "an open book with a flame rising from its pages",
    "sextet": "six burning candles of different heights standing in a row",
    "death_knell": "a large church bell with a skull carved on it",
}

# Pages, options, marks of the map, numbers of the hero, boons and afflictions.
MARKS = {
    "hero": "a closed knight's great helm with a crest, front view",
    "skills": "an upright sword in front of a large flame",
    "journal": "an open book with a hanging ribbon",
    "map": "a half unrolled map with a dotted path and a cross mark",
    "trade": "a balance scale with two bowls",
    "options": "a cogwheel with eight thick teeth and a round hole",
    "leave": "an open arched doorway with three steps leading up to it",
    "resume": "a burning torch held upright",
    "begin": "a war banner on a pole with a split tail",
    "fallen": "a human skull, front view",
    "bones": "a skull above two crossed bones",
    "loud": "a hand bell",
    "effects": "a sword striking a round shield with sparks flying",
    "language": "a quill pen writing on a scroll",
    "quality": "a large cut gemstone with facets, front view",
    "shaking": "a stone tower breaking apart with cracks",
    "numbers": "a claw mark of three slashes with drops of blood below",
    "well": "a round stone well with a small roof and a bucket",
    "merchant": "a full coin purse tied with a cord",
    "shrine": "a small gothic canopy on four columns with a gem floating below it",
    "chest": "a closed treasure chest with an arched lid and iron bands, front view",
    "gate": "a heavy iron portcullis hanging in a pointed gothic arch, front view",
    "rift": "a jagged vertical lens-shaped tear with splinters around it",
    "way": "a standing ring of broken stones like a portal",
    "seal": "a round wax seal with a flame emblem and two ribbons",
    "altar": "a stone altar block with a burning bowl on top",
    "person": "the bust of a hooded pilgrim, front view",
    "read": "an unrolled scroll with lines",
    "pray": "two hands folded in prayer, side view",
    "take": "an open hand reaching upward to grasp",
    "discard": "a broken sword, the blade snapped in two",
    "sell": "a stack of coins with one coin leaning on it",
    "gold": "one round coin with a small sun emblem",
    "temper": "a blacksmith's hammer above an anvil",
    "lock": "a heavy padlock, closed, front view",
    "flask": "a round potion bottle with a cork, half filled",
    "home": "a campfire of crossed logs with a tall flame",
    "sword": "a straight sword pointing up",
    "axe": "a double-bladed battle axe",
    "grip": "an armoured hand gripping the hilt of a sword",
    "palm": "an open hand with an eight-pointed star of light above it",
    "burst": "an eight-pointed star burst with long and short points",
    "cleft": "a skull split by an axe blade",
    "wing": "one spread bird wing",
    "heart": "a simple heart",
    "guard": "a round shield with a boss and rivets, front view",
    "fang": "a drop of blood between two long fangs",
    "harvest": "a skull with a small heart below it",
    "hourglass": "an hourglass with sand",
    "flow": "a drop falling into water with two ripples",
    "stride": "a medieval pointed leather boot in profile running to the right, three long horizontal speed lines behind its heel",
    "flame": "one single simple flame",
    "blood": "three drops of blood",
    "icicle": "a row of hanging icicles",
    "cracked": "a shield with a deep crack through it",
    "cleanse": "a pitcher pouring water",
    "snow": "one simple six-armed snowflake",
    "maw": "a wide open mouth full of fangs, front view",
    "grave_hand": "a skeletal hand reaching up out of the ground",
    "gauntlets": "one medieval plate gauntlet with segmented steel fingers and a flared cuff, upright, front view",
    "boots": "a pair of armoured boots, front view",
    "amulet": "a pendant amulet with a gem on a chain",
    "ring": "a finger ring with a large gem",
    "summit": "a five-pointed royal crown",
    "camp": "a pointed tent with an open entrance",
}

SKILL = (
    "Hand-painted dark fantasy action role-playing game skill icon, square, full bleed: {}. Bold simple silhouette, one large subject that fills the "
    "whole square, strong saturated {} glow as the only colour, deep black cracked stone behind it, high contrast, painterly brush work, grim mood, "
    "readable when shrunk to 64 pixels. No frame, no ring, no border, no text, no letters."
)
SKILLS = {
    "nova": ("a dark armoured knight seen from above in the middle of a whirling ring of fire drawn by three curved sword cuts", "orange fire"),
    "verdict": ("one colossal ornate gothic greatsword falling point first out of the night sky, wrapped in golden light, the ground bursting beneath its tip", "golden"),
    "storm": ("a dense volley of long bone-white arrows plunging diagonally from the upper right down to the lower left, a thin streak of light behind every arrow, sparks and splinters where they strike the stone", "white and violet"),
    "comet": ("an enormous burning comet with a white molten core and black crust crashing down diagonally, a sea of fire spreading below", "red and orange fire"),
    "choir": ("four hooded skeletons rising side by side out of cracked ground with raised hands, ghost light streaming from their open mouths", "teal ghost"),
    "soulbolt": ("a pale human skull wrapped in ghost fire flying to the upper right like a comet", "teal ghost"),
    "recall": ("a large spectral open hand drawing a glowing wisp of a soul into its palm", "teal ghost"),
    "exchange": ("two spirits circling each other head to tail like a whirl, one a dark hooded figure, the other a bright ghost with antlers", "teal ghost"),
    "volley": ("a spectral skeleton knight with a stag skull and antlers leaping down with a long blade, a burst of light where it strikes", "teal ghost"),
    "bulwark": ("a spectral skeleton knight with a stag skull and antlers standing behind a huge glowing round shield", "teal ghost"),
    "covenant": ("a stag skull with antlers and blazing eyes, broken chains bursting away from it", "teal ghost"),
    "sacrifice": ("an iron soul lantern exploding, its shards flying outward around a blinding white core", "teal ghost"),
}

FACE = (
    "Painted portrait for a dark fantasy role-playing game, head and shoulders, three-quarter view turned slightly to the right, face in the upper half of the picture: {}. "
    "Warm ember light from the lower left, cold blue rim light from the right, almost black background with a little smoke, realistic oil painting, sharp detail in the face, no text, no frame."
)
FACES = {
    "edda": "a stern steward woman of about sixty, long silver-grey hair in one braid over the shoulder, sharp kind face, high collar of a charcoal wool coat with tarnished bronze clasps, deep teal scarf",
    "vey": "a sturdy older camp trader, weathered face with a short grey beard, wool cap, thick fur-lined brown leather coat over a linen shirt",
    "watchman": "a tired pilgrim soldier on night watch, wide-brimmed iron kettle helmet over a mail coif, faded blue-grey tabard, wool scarf",
    "captain": "the captain of a night watch, a weathered broad man of about fifty with a scar through one eyebrow and a thick grey moustache, wide-brimmed dark iron kettle helmet over a mail coif, scuffed reddish-brown leather breastplate over pale blue cloth, a small bronze bell on a cord around the neck",
    "sutler": "an old trader who follows an army, weathered face with a short grey beard and a broken nose, sly half smile, lumps of pale wax in the ears, grey wool cap, fur-lined brown leather coat",
    "bound_1": "a gaunt young soldier with sunken cheeks and cracked lips, sleepless wide eyes, wide-brimmed dark iron kettle helmet pushed back, torn pale blue cloth, a thick rope around chest and shoulders",
    "bound_2": "an exhausted old soldier with white stubble and closed eyes, the mouth half open as if singing without a voice, wide-brimmed dark iron kettle helmet, torn pale blue cloth, a thick rope around the shoulders",
    "bound_3": "a soldier of about thirty with wet black hair under a wide-brimmed dark iron kettle helmet, a bruise on the cheek, looking down past the viewer, torn pale blue cloth, a thick rope around the shoulders",
    "malrec": "the keeper of ash, a gigantic burned high priest with charred black skin full of glowing orange cracks, a tall iron mitre crown with burning edges, a beard of ash, a thick iron collar with chains",
    "vhal": "the warden of a sealed vault, a tall ceremonial knight in blackened gothic plate with tarnished gold edges, a closed helm in the shape of a stern crowned face, a flat iron ring like a halo behind the head",
    "vesper": "the warden of a cursed bell, head and shoulders covered by a large cracked bronze bell worn like a helmet with a narrow dark opening glowing teal inside, dark teal monk's robe, ropes",
    "nyxara": "the matron of a hollow choir, a regal undead queen in a high-collared black and deep teal mourning gown, a crown of thin silver organ pipes, a white porcelain mask with calm closed eyes and a crack that glows teal, a long dark veil",
}

PLACES = {
    "abbey": "Wide dark fantasy landscape painting: the burned ruin of a gothic pilgrims' abbey above a deep gorge at night, steel-blue moonlit fog, black broken arches, a narrow road with a few small warm fires, tiny lone wanderer, vast sky with drifting ash, cinematic composition, realistic matte painting, no text.",
    "bastion": "Wide dark fantasy landscape painting: a hollow gothic fortress around a giant cracked bronze bell hanging in a broken tower at night, cold teal ghost light glowing from within, rows of dead soldiers' banners, fog, tiny lone wanderer on a bridge, cinematic composition, realistic matte painting, no text.",
    "dawn": "Wide dark fantasy landscape painting: first grey dawn over a burned gothic abbey, the great round bronze door stands open and warm light falls out of it over wet flagstones, ash settles like snow, tiny lone knight walking away with a sword over the shoulder, cinematic composition, realistic matte painting, no text.",
    "grave": "Wide dark fantasy painting: a knight's sword stuck upright in black wet ground between old gravestones at night, a torn red cape caught on it, dying embers around, steel-blue fog, nobody there, low camera, cinematic composition, realistic matte painting, no text.",
}

PAPER = {
    "parchment": "Flat scan of one sheet of very old dark brown parchment filling the whole picture, stained, faint fibres and creases, slightly darker and burnt towards the edges, even light from above, completely empty, no writing, no drawing, no objects.",
    "vellum": "Flat scan of one sheet of aged pale vellum filling the whole picture, warm ivory brown, subtle stains and folds, soft wear, even light from above, completely empty, no writing, no drawing, no objects.",
}

GROUPS = {
    "signs": ({n: SIGN.format(t) for n, t in {**TALENTS, **MARKS}.items()}, "512x512", (1, 2, 3)),
    "skills": ({n: SKILL.format(*t) for n, t in SKILLS.items()}, "640x640", (1, 2, 3, 4)),
    "faces": ({n: FACE.format(t) for n, t in FACES.items()}, "640x768", (1, 2, 3)),
    "places": (PLACES, "1344x768", (1, 2, 3)),
    "paper": (PAPER, "1024x1024", (1, 2)),
}


def main():
    painter, out, *only = sys.argv[1:]
    for group, (pictures, size, seeds) in GROUPS.items():
        for name, prompt in pictures.items():
            if only and group not in only and name not in only:
                continue
            for seed in seeds:
                path = Path(out) / group / f"{name}_{seed}.png"
                if not path.exists():
                    path.parent.mkdir(parents=True, exist_ok=True)
                    subprocess.run([painter, "klein", str(path), size, str(seed), prompt], stdin=subprocess.DEVNULL, check=False)


if __name__ == "__main__":
    main()
