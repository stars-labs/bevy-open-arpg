//! What is written down of a hero, and where: one book for every class.

use crate::chapter::ChapterId;
use crate::hero::{Arsenal, ClassId, Growth, Hero};
use crate::loot::{Gear, Luck};
use crate::quest::Journey;
use crate::{GameState, running};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Changes when old books can no longer be read.
const EDITION: u32 = 1;
/// Seconds between two times of writing.
const OFTEN: f32 = 20.0;

/// The hero who sets out, and everything they have done.
#[derive(Resource, Clone, Debug, Serialize, Deserialize)]
pub struct Record {
    edition: u32,
    pub class: ClassId,
    pub growth: Growth,
    pub gear: Gear,
    pub luck: Luck,
    /// Skills of the slots by their names, and the rune of every skill.
    pub chosen: [Option<String>; 4],
    pub runes: Vec<Option<bool>>,
    pub chapter: ChapterId,
    pub journey: Journey,
    /// Pages that have been read.
    pub pages: Vec<(ChapterId, usize)>,
    /// Seconds played.
    pub time: f64,
    /// The higher, the later it was written.
    pub order: u64,
}

impl Default for Record {
    fn default() -> Self {
        Self::new(ClassId::default(), 1)
    }
}

impl Record {
    pub fn new(class: ClassId, level: u32) -> Self {
        Self {
            edition: EDITION,
            class,
            growth: Growth::new(level),
            gear: Gear::new(class),
            luck: Luck::default(),
            chosen: default(),
            runes: Vec::new(),
            chapter: ChapterId::default(),
            journey: Journey::default(),
            pages: Vec::new(),
            time: 0.0,
            order: 0,
        }
    }

    /// The hero's skills as they were left.
    pub fn arsenal(&self) -> Arsenal {
        let mut arsenal = Arsenal::new(self.class, self.growth.level);
        let skills = &arsenal.class.skills;
        for (slot, chosen) in self.chosen.iter().enumerate() {
            let Some(id) = chosen else { continue };
            let known = |index: &usize| {
                let skill = &skills[*index];
                skill.id == id && skill.slot as usize == slot && skill.level <= self.growth.level
            };
            if let Some(index) = (0..skills.len()).find(known) {
                arsenal.chosen[slot] = Some(index);
            }
        }
        for (own, rune) in arsenal.runes.iter_mut().zip(&self.runes) {
            *own = *rune;
        }
        arsenal
    }

    /// Notes what the hero has become.
    pub fn take_down(&mut self, growth: &Growth, gear: &Gear, arsenal: &Arsenal, luck: Luck) {
        self.growth = growth.clone();
        self.gear = gear.clone();
        self.luck = luck;
        self.runes.clone_from(&arsenal.runes);
        self.chosen = arsenal
            .chosen
            .map(|index| index.map(|index| arsenal.class.skills[index].id.to_string()));
    }

    fn read(text: &str) -> Option<Self> {
        let mut record: Self = ron::from_str(text).ok()?;
        if record.edition != EDITION {
            return None;
        }
        record.gear.sift(record.class);
        Some(record)
    }

    /// The book of a class, if there is one that can be read.
    pub fn of(class: ClassId) -> Option<Self> {
        Self::read(&shelf::take(&file(class))?)
    }

    /// The book that was written last.
    pub fn latest() -> Option<Self> {
        let books = ClassId::ALL.into_iter().filter_map(Self::of);
        books.max_by_key(|record| record.order)
    }

    fn write(&self) {
        match ron::to_string(self) {
            Ok(text) => shelf::put(&file(self.class), &text),
            Err(error) => error!("the hero cannot be written down: {error}"),
        }
    }
}

fn file(class: ClassId) -> String {
    format!("{class:?}").to_ascii_lowercase()
}

/// Whether anything is written at all; trials and captures leave no traces.
#[derive(Resource, Default)]
pub struct Keeping(pub bool);

/// Asks for the book to be written now.
#[derive(Message, Clone, Copy, Debug)]
pub struct WriteDown;

pub fn plugin(app: &mut App) {
    app.init_resource::<Record>()
        .init_resource::<Keeping>()
        .add_message::<WriteDown>()
        .add_systems(Update, follow.run_if(running))
        .add_systems(
            OnExit(GameState::Playing),
            |mut asked: MessageWriter<WriteDown>| {
                asked.write(WriteDown);
            },
        )
        .add_systems(Last, write);
}

/// Copies what the hero has become into the record.
fn follow(
    time: Res<Time>,
    luck: Res<Luck>,
    mut record: ResMut<Record>,
    mut wait: Local<f32>,
    mut asked: MessageWriter<WriteDown>,
    hero: Query<(&Growth, &Gear, &Arsenal), With<Hero>>,
) {
    let Ok((growth, gear, arsenal)) = hero.single() else {
        return;
    };
    record.time += time.delta_secs_f64();
    *wait += time.delta_secs();
    if *wait < 1.0 {
        return;
    }
    let often = (record.time as f32 % OFTEN) < *wait;
    *wait = 0.0;
    record.take_down(growth, gear, arsenal, *luck);
    if often {
        asked.write(WriteDown);
    }
}

fn write(keeping: Res<Keeping>, mut asked: MessageReader<WriteDown>, mut record: ResMut<Record>) {
    if asked.read().count() == 0 || !keeping.0 {
        return;
    }
    record.order = record.order.max(now());
    record.write();
}

#[cfg(not(target_arch = "wasm32"))]
fn now() -> u64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    since.map_or(0, |since| since.as_secs())
}

#[cfg(target_arch = "wasm32")]
fn now() -> u64 {
    (js_sys::Date::now() / 1000.0) as u64
}

/// Where the books stand.
#[cfg(not(target_arch = "wasm32"))]
pub mod shelf {
    use std::path::PathBuf;

    fn place() -> Option<PathBuf> {
        let own = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from);
        let home = || {
            let home = std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?;
            Some(PathBuf::from(home).join(".local/share"))
        };
        Some(own.or_else(home)?.join("bevy-open-arpg"))
    }

    pub fn take(name: &str) -> Option<String> {
        std::fs::read_to_string(place()?.join(format!("{name}.ron"))).ok()
    }

    /// Writes beside the old book first: a crash leaves one of the two whole.
    pub fn put(name: &str, text: &str) {
        let Some(place) = place() else { return };
        let (new, old) = (
            place.join(format!("{name}.new")),
            place.join(format!("{name}.ron")),
        );
        let done = std::fs::create_dir_all(&place)
            .and_then(|()| std::fs::write(&new, text))
            .and_then(|()| std::fs::rename(&new, &old));
        if let Err(error) = done {
            bevy::log::error!("{}: {error}", old.display());
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub mod shelf {
    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }

    pub fn take(name: &str) -> Option<String> {
        storage()?
            .get_item(&format!("bevy-open-arpg/{name}"))
            .ok()?
    }

    pub fn put(name: &str, text: &str) {
        if let Some(storage) = storage() {
            // A full or forbidden storage: the game goes on without a book.
            let _ = storage.set_item(&format!("bevy-open-arpg/{name}"), text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dice::Dice;
    use crate::loot::{Item, Rarity};

    #[test]
    fn what_is_written_can_be_read_again() {
        let mut record = Record::new(ClassId::Embercaller, 7);
        record.growth.take(1);
        let mut dice = Dice::new(9);
        for rarity in [Rarity::Magic, Rarity::Rare, Rarity::Legendary] {
            let item = Item::make(&mut dice, record.class, 7, rarity);
            record.gear.receive(item).unwrap();
        }
        record.gear.put_on(0);
        record.chosen[2] = Some("ashlance".into());
        record.runes = vec![None, Some(true)];
        record.pages.push((ChapterId::AshenReliquary, 2));
        let text = ron::to_string(&record).unwrap();
        let back = Record::read(&text).unwrap();
        assert_eq!(ron::to_string(&back).unwrap(), text);
        let arsenal = back.arsenal();
        let third = arsenal.chosen[2].map(|index| arsenal.class.skills[index].id);
        assert_eq!(third, Some("ashlance"));
        assert_eq!(arsenal.runes[1], Some(true));
    }

    #[test]
    fn a_book_of_another_edition_is_left_closed() {
        let mut record = Record::new(ClassId::Warden, 1);
        record.edition = 0;
        assert!(Record::read(&ron::to_string(&record).unwrap()).is_none());
        assert!(Record::read("something else").is_none());
    }
}
