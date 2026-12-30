//! The keys before the play: the arrows go from one thing to the next, Enter presses it. What
//! they stand on glows as if the pointer were over it. As soon as the mouse moves, it leads.

use super::look::Form;
use super::page::{Desk, share_of};
use super::press::{Act, Front, Pick, Pressed, Spot, Things, Under};
use super::title::Books;
use crate::settings::Settings;
use crate::sound::Cue;
use bevy::prelude::*;

const WAYS: [(KeyCode, Vec2); 4] = [
    (KeyCode::ArrowLeft, Vec2::NEG_X),
    (KeyCode::ArrowRight, Vec2::X),
    (KeyCode::ArrowUp, Vec2::NEG_Y),
    (KeyCode::ArrowDown, Vec2::Y),
];
/// Share of its way that a slider goes at a time.
const NOTCH: f32 = 0.1;

#[derive(Resource, Default)]
pub struct Cursor {
    /// What the keys have led to, and where it was.
    on: Option<(Act, Vec2)>,
    /// What lay open then.
    sheet: Option<(Front, bool)>,
    /// What glows because of them.
    lit: Option<Entity>,
}

pub fn steer(
    keys: Res<ButtonInput<KeyCode>>,
    form: Res<Form>,
    desk: Res<Desk>,
    books: Res<Books>,
    settings: Res<Settings>,
    mut under: ResMut<Under>,
    mut cursor: ResMut<Cursor>,
    mut things: Things,
    mut pressed: MessageWriter<Pressed>,
    mut cues: MessageWriter<Cue>,
) {
    let sheet = Some((desk.front, desk.ask.is_some()));
    if cursor.sheet != sheet || under.leads {
        cursor.on = None;
    }
    cursor.sheet = sheet;
    let spots = things.spots();
    let mut here = stand(&spots, &cursor, &under, &desk);
    let way = WAYS.iter().find(|(key, _)| keys.just_pressed(*key));
    let enter = keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]);
    if let Some(spot) = here
        && (way.is_some() || enter)
    {
        under.leads = false;
        let mut say = |act: Act, x: f32| {
            let at = Vec2::new(x, 0.5);
            let held = false;
            pressed.write(Pressed { act, at, held });
        };
        match (&spot.act, way) {
            (Act::Set(choice), Some((_, way))) if spot.act.slides() && way.x != 0.0 => {
                let share = share_of(*choice, &settings) + way.x * NOTCH;
                say(spot.act.clone(), share.clamp(0.0, 1.0));
            }
            (_, Some((_, way))) => {
                if let Some(next) = towards(spot, *way, &spots, &desk) {
                    here = Some(next);
                    // Who is stood on is chosen.
                    if is_hero(&next.act) {
                        say(next.act.clone(), 0.5);
                    } else {
                        cues.write(Cue::say("ui_move"));
                    }
                }
            }
            (Act::Pick(Pick::Class(class)), None) => say(Act::Wish(books.next(*class)), 0.5),
            (act, None) if !act.slides() => say(act.clone(), 0.5),
            _ => {}
        }
        cursor.on = here.map(|spot| (spot.act.clone(), spot.room.center()));
    }
    // Fingers need no light to begin with.
    let shown = !under.leads && (cursor.on.is_some() || !form.touch);
    let lit = here.filter(|_| shown).map(|spot| spot.node);
    if cursor.lit != lit {
        if let Some(mut mood) = cursor.lit.and_then(|old| things.moods.get_mut(old).ok()) {
            mood.over = under.node == cursor.lit;
        }
        cursor.lit = lit;
    }
    if let Some(mut mood) = lit.and_then(|node| things.moods.get_mut(node).ok())
        && !mood.over
    {
        mood.over = true;
    }
}

/// What the keys stand on; if it has become something else, what is there now. To begin with
/// what the mouse rests on, the chosen hero, or whatever comes first and leads on.
fn stand<'a>(spots: &'a [Spot], cursor: &Cursor, under: &Under, desk: &Desk) -> Option<&'a Spot> {
    let find = |own: &dyn Fn(&Spot) -> bool| spots.iter().find(|spot| own(spot));
    if let Some((act, at)) = &cursor.on {
        let far = |spot: &&Spot| spot.room.center().distance(*at);
        return find(&|spot| spot.act == *act)
            .or_else(|| spots.iter().min_by(|a, b| far(a).total_cmp(&far(b))));
    }
    // The first answer to a question is the harmless one.
    let leads_on = |spot: &Spot| spot.act != Act::Back || desk.ask.is_some();
    find(&|spot| Some(spot.node) == under.node)
        .or_else(|| find(&|spot| spot.act == Act::Pick(Pick::Class(desk.class()))))
        .or_else(|| find(&leads_on))
        .or(spots.first())
}

fn is_hero(act: &Act) -> bool {
    matches!(act, Act::Pick(Pick::Class(_)))
}

/// The next thing that way: what lies straight ahead comes before what is near.
fn towards<'a>(from: &Spot, way: Vec2, spots: &'a [Spot], desk: &Desk) -> Option<&'a Spot> {
    // From elsewhere the way leads back to the chosen hero, not to another one.
    let open = |spot: &&Spot| {
        !is_hero(&spot.act)
            || is_hero(&from.act)
            || spot.act == Act::Pick(Pick::Class(desk.class()))
    };
    let far = |spot: &&Spot| {
        let ahead = (spot.room.center() - from.room.center()).dot(way);
        let apart = spot.room.min.max(from.room.min) - spot.room.max.min(from.room.max);
        let aside = apart.dot(way.perp().abs()).max(0.0);
        let off = (spot.room.center() - from.room.center()).dot(way.perp());
        (ahead > 4.0).then_some(ahead + aside * 3.0 + off.abs() * 0.2)
    };
    spots
        .iter()
        .filter(open)
        .filter_map(|spot| Some((far(&spot)?, spot)))
        .min_by(|(a, _), (b, _)| a.total_cmp(b))
        .map(|(_, spot)| spot)
}
