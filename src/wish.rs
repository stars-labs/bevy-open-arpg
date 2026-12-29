//! What the player asks for on the pages of the interface. The interface only asks; here
//! it is granted or refused, whether the world stands still or not.

use crate::chapter::{ActiveChapter, ChapterId};
use crate::combat::Vitals;
use crate::dice::Dice;
use crate::door::Bound;
use crate::foe::{Foe, Rank};
use crate::hero::{Arsenal, ClassId, Growth, Hero};
use crate::loot::{Find, Gear, Item, Luck, Place, Rarity, Stock, drop_beside};
use crate::quest::{Journey, tale};
use crate::record::{Record, WriteDown};
use crate::world::Ground;
use crate::{GameState, Page};
use bevy::prelude::*;

#[derive(Message, Clone, Debug, PartialEq)]
pub enum Wish {
    /// Puts on the thing at this place of the bag.
    Wear(usize),
    TakeOff(Place),
    /// Throws a thing of the bag on the ground.
    Discard(usize),
    /// Has looked at a thing of the bag: it is new no longer.
    Seen(usize),
    Sell(usize),
    /// Sells everything in the bag that is not rarer than this.
    SellUpTo(Rarity),
    Buy(usize),
    /// Lifts what is worn to the hero's level.
    Temper(Place),
    /// Takes the next talent of a branch, or gives all of them back.
    Learn(usize),
    Unlearn,
    /// Puts a skill into its slot; chooses the first or the second rune of a skill, or none.
    Skill(usize),
    Rune(usize, Option<bool>),
    /// Comes back to life where the hero last found rest.
    Rise,
    /// Goes to a well that has been found.
    Travel(String),
    /// A new hero sets out; the one of a class goes on; back to the title.
    Begin(ClassId),
    Resume(ClassId),
    Leave,
    /// The story is told; the hero walks it once more.
    Again,
}

/// How a wish went; for sound and for the interface.
#[derive(Message, Clone, Debug, PartialEq)]
pub struct Granted {
    pub wish: Wish,
    pub done: bool,
}

pub fn plugin(app: &mut App) {
    app.add_message::<Wish>()
        .add_message::<Granted>()
        .add_systems(
            Update,
            (
                own.run_if(in_state(GameState::Playing)),
                go.run_if(not(in_state(GameState::Loading))),
            )
                .chain(),
        );
}

type Owner<'a> = (
    &'a mut Gear,
    &'a mut Growth,
    &'a mut Arsenal,
    &'a Vitals,
    &'a Transform,
);

/// Things, talents and skills.
fn own(
    mut commands: Commands,
    mut wishes: MessageReader<Wish>,
    mut granted: MessageWriter<Granted>,
    mut dice: ResMut<Dice>,
    mut stock: ResMut<Stock>,
    ground: Res<Ground>,
    mut hero: Query<Owner, With<Hero>>,
) {
    let Ok((mut gear, mut growth, mut arsenal, vitals, place)) = hero.single_mut() else {
        wishes.clear();
        return;
    };
    for wish in wishes.read() {
        let done = match wish {
            _ if vitals.dead => false,
            Wish::Wear(index) => {
                let fits = |item: &Item| item.fits(arsenal.class.id) && item.level <= growth.level;
                let may = gear.bag.get(*index).is_some_and(fits);
                if may {
                    gear.put_on(*index);
                }
                may
            }
            Wish::TakeOff(place) => gear.take_off(*place),
            Wish::Discard(index) => {
                let there = *index < gear.bag.len();
                if there {
                    let find = Find::Item(gear.bag.remove(*index));
                    drop_beside(&mut commands, &mut dice, &ground, find, place.translation);
                }
                there
            }
            Wish::Seen(index) => {
                let item = gear.bypass_change_detection().bag.get_mut(*index);
                let news = item.is_some_and(|item| std::mem::take(&mut item.new));
                if news {
                    gear.set_changed();
                }
                news
            }
            Wish::Sell(index) => gear.sell(*index).is_some(),
            Wish::SellUpTo(rarity) => gear.sell_up_to(*rarity) > 0,
            Wish::Buy(index) => stock.buy(*index, &mut gear),
            Wish::Temper(place) => {
                let level = growth.level;
                gear.temper(*place, level)
            }
            Wish::Learn(branch) => growth.take(*branch),
            Wish::Unlearn => {
                growth.unlearn();
                true
            }
            Wish::Skill(index) => arsenal.choose(*index, growth.level),
            Wish::Rune(index, rune) => arsenal.engrave(*index, *rune, growth.level),
            Wish::Rise
            | Wish::Travel(_)
            | Wish::Begin(_)
            | Wish::Resume(_)
            | Wish::Leave
            | Wish::Again => {
                continue;
            }
        };
        granted.write(Granted {
            wish: wish.clone(),
            done,
        });
    }
}

/// Where the hero is, and who.
fn go(
    mut wishes: MessageReader<Wish>,
    mut granted: MessageWriter<Granted>,
    chapter: Res<ActiveChapter>,
    mut record: ResMut<Record>,
    mut journey: ResMut<Journey>,
    mut luck: ResMut<Luck>,
    mut write: MessageWriter<WriteDown>,
    mut page: ResMut<NextState<Page>>,
    mut state: ResMut<NextState<GameState>>,
    mut bound: ResMut<Bound>,
    hero: Query<(&Growth, &Gear, &Arsenal, &Vitals), With<Hero>>,
    foes: Query<(&Foe, &Vitals)>,
) {
    for wish in wishes.read() {
        let done = match wish {
            Wish::Rise | Wish::Travel(_) | Wish::Leave => {
                let Ok((growth, gear, arsenal, vitals)) = hero.single() else {
                    continue;
                };
                let may = match wish {
                    Wish::Travel(well) => !vitals.dead && journey.has_used(well),
                    Wish::Rise => vitals.dead,
                    _ => true,
                };
                if may {
                    record.take_down(growth, gear, arsenal, *luck);
                    if *wish == Wish::Rise {
                        let before = |(foe, vitals): &(&Foe, &Vitals)| {
                            foe.rank == Rank::Boss && !vitals.dead
                        };
                        for (foe, vitals) in foes.iter().filter(before) {
                            journey.leave_wound(foe.id, vitals.share());
                        }
                    }
                    journey.leave_unfinished(tale(chapter.0));
                    if let Wish::Travel(well) = wish {
                        journey.settle(well);
                    }
                    record.journey = journey.clone();
                    write.write(WriteDown);
                    state.set(if *wish == Wish::Leave {
                        GameState::Menu
                    } else {
                        GameState::Playing
                    });
                }
                may
            }
            Wish::Begin(_) | Wish::Resume(_) => {
                let new = match wish {
                    Wish::Begin(class) => Some(Record::new(*class, 1)),
                    Wish::Resume(class) => Record::of(*class),
                    _ => None,
                };
                let done = new.is_some();
                if let Some(new) = new {
                    *luck = new.luck;
                    *record = new;
                    write.write(WriteDown);
                    bound.enter_chapter(&mut state);
                }
                done
            }
            Wish::Again => {
                let told = journey.step >= tale(chapter.0).steps.len();
                let hero = hero.single().ok().filter(|_| told);
                if let Some((growth, gear, arsenal, _)) = hero {
                    record.take_down(growth, gear, arsenal, *luck);
                    let first = ChapterId::default();
                    set_out_for(first, &mut record, &mut bound, &mut state);
                    write.write(WriteDown);
                }
                hero.is_some()
            }
            _ => continue,
        };
        if done {
            page.set(Page::None);
        }
        granted.write(Granted {
            wish: wish.clone(),
            done,
        });
    }
}

/// The chapter that follows.
pub fn set_out_for(
    to: ChapterId,
    record: &mut Record,
    bound: &mut Bound,
    state: &mut NextState<GameState>,
) {
    record.journey = Journey::default();
    record.chapter = to;
    bound.enter_chapter(state);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::Arena;
    use crate::loot::ROOM;
    use crate::world::Ground;

    fn ask(arena: &mut Arena, wish: Wish) -> bool {
        arena.app.world_mut().write_message(wish.clone());
        arena.step();
        let world = arena.app.world();
        let mut cursor = bevy::ecs::message::MessageCursor::default();
        let granted = world.resource::<Messages<Granted>>();
        cursor
            .read(granted)
            .filter(|granted| granted.wish == wish)
            .last()
            .expect("an answer")
            .done
    }

    #[test]
    fn things_are_worn_sold_and_bought_even_while_the_world_stands_still() {
        let mut arena = Arena::new(ClassId::Stalker, 6, Ground::flat(2), 3);
        let made =
            |place| Item::make_for(&mut Dice::new(5), ClassId::Stalker, 6, Rarity::Rare, place);
        arena.change::<Gear>(arena.hero, |gear| {
            gear.receive(made(Place::Helm)).unwrap();
            gear.receive(made(Place::Ring)).unwrap();
            gear.gold = 5_000;
        });
        let page = arena.app.world_mut().resource_mut::<NextState<Page>>();
        page.into_inner().set(Page::Hero);
        arena.step();
        assert!(ask(&mut arena, Wish::Wear(0)));
        assert!(ask(&mut arena, Wish::Sell(0)));
        assert!(!ask(&mut arena, Wish::Sell(0)), "the bag is empty");
        assert!(ask(&mut arena, Wish::Buy(0)));
        assert!(!ask(&mut arena, Wish::Buy(0)), "it is gone");
        assert!(ask(&mut arena, Wish::Learn(1)));
        let gear = arena.get::<Gear>(arena.hero);
        assert_eq!(gear.bag.len(), 1);
        assert!(gear.worn(Place::Helm).is_some());
        assert!(gear.bag.len() <= ROOM);
    }

    #[test]
    fn a_thing_is_new_until_it_was_looked_at() {
        let mut arena = Arena::new(ClassId::Warden, 2, Ground::flat(2), 3);
        let item = Item::make(&mut Dice::new(5), ClassId::Warden, 2, Rarity::Magic);
        arena.change::<Gear>(arena.hero, |gear| gear.receive(item).unwrap());
        assert!(arena.get::<Gear>(arena.hero).bag[0].new);
        assert!(ask(&mut arena, Wish::Seen(0)));
        assert!(!arena.get::<Gear>(arena.hero).bag[0].new);
        assert!(!ask(&mut arena, Wish::Seen(0)), "it was seen before");
    }

    #[test]
    fn what_is_too_high_for_the_hero_is_not_worn() {
        let mut arena = Arena::new(ClassId::Warden, 2, Ground::flat(2), 3);
        let high = Item::make_for(
            &mut Dice::new(5),
            ClassId::Warden,
            9,
            Rarity::Magic,
            Place::Helm,
        );
        arena.change::<Gear>(arena.hero, |gear| gear.receive(high.clone()).unwrap());
        assert!(!ask(&mut arena, Wish::Wear(0)));
        assert_eq!(arena.get::<Gear>(arena.hero).bag.len(), 1);
    }
}
