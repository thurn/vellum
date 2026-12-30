//! The `PlayerMarks` store holds player designations, day and night, each player's speed and
//! each player’s place in a dungeon.
//!
//! Nothing is written here in a game whose table lacks [`Capability::PlayerMarks`], so an
//! ordinary game keeps it empty and hashes as it did before the store.
//!
//! Implements: CR 309.3, CR 702.131c, CR 702.131d, CR 702.195b, CR 702.195c, CR 726.3, CR 726.4, CR 727.3, CR 727.4

use std::hash::{Hash, Hasher};

use vellum_card::PlayerDesignation;

use crate::event::Event;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::ids::SlotId;
use crate::invariants::{Violation, check};
use crate::layout::{Layout, Number as _, Small, Table, UnsignedNumber as _};
use crate::player_set::PlayerSet;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// Where a player is in a dungeon: written by the rules of venturing, and empty until a game
/// keeps dungeons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DungeonPlace {
    place: u8,
    completed: u8,
    completed_mask: u8,
}

impl DungeonPlace {
    /// The dungeon's one-based number in the game table, or zero outside a dungeon.
    pub fn dungeon(self) -> u8 {
        self.place >> 5
    }

    /// The venture marker's zero-based room number.
    pub fn room(self) -> u8 {
        self.place & 31
    }

    /// The total number of completed dungeons, counting repeats.
    pub fn completed(self) -> u8 {
        self.completed
    }

    /// How many different dungeons the player has completed, each once however often: the
    /// numbers of a game's dungeons stand for their names.
    pub fn completed_distinct(self) -> u8 {
        u8::try_from(self.completed_mask.count_ones()).expect("a byte has eight bits")
    }

    /// Whether the player has ever completed this dungeon.
    pub fn has_completed(self, dungeon: u8) -> bool {
        (1..=7).contains(&dungeon) && self.completed_mask & (1 << (dungeon - 1)) != 0
    }
}

/// Whether it is day or night, or neither, as it is until a permanent with
/// daybound or nightbound or an effect first makes it day.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DayNight {
    #[default]
    Neither,
    Day,
    Night,
}

/// What is marked on the players and the game: the holder of each designation, day or
/// night, each player's speed and each player's place in a dungeon. Eight bytes in
/// [`Small`], whose two words are bytes; [`Large`](crate::Large)'s are 64 bits, room for each of
/// its six seats.
///
/// - `holders`: from bit 0 the monarch and then the player with the initiative (by
///   [`PlayerDesignation::index`], each 0 for nobody and otherwise one more than the holder's
///   seat), in as many bits each as that needs ([`PlayerMarks::HOLDER_BITS`]: 2 in `Small`),
///   then a bit for each seat that has the city's blessing and a bit for each seat that has an
///   enduring story, which fill the byte in `Small`.
/// - `game`: bits 0 and 1 day or night ([`DayNight`], written only in a game with
///   [`Capability::DayNight`]), then three bits for each seat's speed (from 0 to 4, written
///   only in a game with [`Capability::Speed`]).
/// - `dungeons`: each player's place in a dungeon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PlayerMarks<L: Layout = Small> {
    holders: L::Count,
    game: L::Count,
    dungeons: L::PerPlayer<DungeonPlace>,
}

impl Copy for PlayerMarks<Small> {}

impl<L: Layout> Default for PlayerMarks<L> {
    fn default() -> Self {
        PlayerMarks {
            holders: L::Count::ZERO,
            game: L::Count::ZERO,
            dungeons: Table::filled(DungeonPlace::default()),
        }
    }
}

/// Nothing while it is empty, as it is in every game with no card that gives a designation,
/// so such a game hashes as it did before the store. The city's blessing and an enduring
/// story are each hashed only while a player has one, and day, night and speed only while one is set, so a game without
/// them hashes as it did before they were kept.
impl<L: Layout> Hash for PlayerMarks<L> {
    fn hash<H: Hasher>(&self, h: &mut H) {
        if !self.is_empty() {
            [
                self.holder(PlayerDesignation::Monarch),
                self.holder(PlayerDesignation::Initiative),
            ]
            .hash(h);
            let blessed = self.having(PlayerDesignation::CitysBlessing);
            if !blessed.is_empty() {
                blessed.hash(h);
            }
            let storied = self.having(PlayerDesignation::EnduringStory);
            if !storied.is_empty() {
                (PlayerDesignation::EnduringStory, storied).hash(h);
            }
            self.dungeons.hash(h);
            if self.game != L::Count::ZERO {
                self.game.hash(h);
            }
        }
    }
}

impl<L: Layout> PlayerMarks<L> {
    /// The bits that name a designation's holder: enough for nobody or any seat.
    const HOLDER_BITS: u32 = L::Slot::PLAYERS.bit_width();
    const HOLDER_MASK: u64 = (1 << Self::HOLDER_BITS) - 1;
    /// The designations any number of players can have at once.
    const SHARED: [PlayerDesignation; 2] = [
        PlayerDesignation::CitysBlessing,
        PlayerDesignation::EnduringStory,
    ];
    const DAY_NIGHT_MASK: u64 = 0b11;
    const SPEED_SHIFT: u32 = 2;
    const SPEED_BITS: u32 = 3;
    const SPEED_MASK: u64 = (1 << Self::SPEED_BITS) - 1;

    fn holder_shift(designation: PlayerDesignation) -> u32 {
        Self::HOLDER_BITS * u32::try_from(designation.index()).expect("a designation's index")
    }

    #[inline]
    fn word(bits: u64) -> L::Count {
        L::Count::try_from_u64(bits).expect("player marks fit the layout's word")
    }

    pub(crate) fn holder(&self, designation: PlayerDesignation) -> Option<Seat> {
        let shift = Self::holder_shift(designation);
        let code = (self.holders.to_u64() >> shift) & Self::HOLDER_MASK;
        code.checked_sub(1)
            .map(|seat| Seat::new(u8::try_from(seat).expect("a seat fits in u8")))
    }

    pub(crate) fn set_holder(&mut self, designation: PlayerDesignation, holder: Option<Seat>) {
        debug_assert!(designation.is_exclusive());
        let shift = Self::holder_shift(designation);
        let value = holder.map_or(0, |seat| u64::from(seat.get()) + 1);
        let holders = self.holders.to_u64();
        self.holders = Self::word((holders & !(Self::HOLDER_MASK << shift)) | (value << shift));
    }

    /// The bit of `player`'s own `designation`, one that any number of players can have.
    fn shared_bit(designation: PlayerDesignation, player: Seat) -> u64 {
        let before = match designation {
            PlayerDesignation::CitysBlessing => 0,
            PlayerDesignation::EnduringStory => L::Slot::PLAYERS,
            PlayerDesignation::Monarch | PlayerDesignation::Initiative => {
                unreachable!("only one player holds it")
            }
        };
        1 << (2 * Self::HOLDER_BITS as usize + before + player.index())
    }

    /// The players who have `designation`, one that any number of players can have.
    fn having(&self, designation: PlayerDesignation) -> PlayerSet {
        let mut having = PlayerSet::default();
        let holders = self.holders.to_u64();
        for player in Seat::ALL.into_iter().take(L::Slot::PLAYERS) {
            if holders & Self::shared_bit(designation, player) != 0 {
                having.insert(player);
            }
        }
        having
    }

    /// Gives `player` a `designation` that any number of players can have.
    pub(crate) fn give(&mut self, designation: PlayerDesignation, player: Seat) {
        self.holders = Self::word(self.holders.to_u64() | Self::shared_bit(designation, player));
    }

    /// Takes from `player` each designation that any number of players can have.
    fn forget(&mut self, player: Seat) {
        for designation in Self::SHARED {
            self.holders =
                Self::word(self.holders.to_u64() & !Self::shared_bit(designation, player));
        }
    }

    /// Whether it is day or night, or neither.
    pub(crate) fn day_night(&self) -> DayNight {
        match self.game.to_u64() & Self::DAY_NIGHT_MASK {
            1 => DayNight::Day,
            2 => DayNight::Night,
            _ => DayNight::Neither,
        }
    }

    /// Makes it day or night, or neither.
    pub(crate) fn set_day_night(&mut self, day_night: DayNight) {
        let value = match day_night {
            DayNight::Neither => 0,
            DayNight::Day => 1,
            DayNight::Night => 2,
        };
        self.game = Self::word((self.game.to_u64() & !Self::DAY_NIGHT_MASK) | value);
    }

    fn speed_shift(player: Seat) -> u32 {
        Self::SPEED_SHIFT + Self::SPEED_BITS * u32::from(player.get())
    }

    /// `player`'s speed, from 0 (they have none) to 4.
    pub(crate) fn speed(&self, player: Seat) -> u8 {
        let speed = (self.game.to_u64() >> Self::speed_shift(player)) & Self::SPEED_MASK;
        u8::try_from(speed).expect("a speed fits in u8")
    }

    /// Sets `player`'s speed, from 0 to 4.
    pub(crate) fn set_speed(&mut self, player: Seat, speed: u8) {
        debug_assert!(speed <= 4, "a speed is at most 4");
        let shift = Self::speed_shift(player);
        let game = self.game.to_u64();
        self.game = Self::word(
            (game & !(Self::SPEED_MASK << shift))
                | ((u64::from(speed) & Self::SPEED_MASK) << shift),
        );
    }

    /// The same marks in layout `M`, which seats every player who holds one.
    pub(crate) fn relayout<M: Layout>(&self) -> PlayerMarks<M> {
        let mut to = PlayerMarks::<M>::default();
        for designation in [PlayerDesignation::Monarch, PlayerDesignation::Initiative] {
            to.set_holder(designation, self.holder(designation));
        }
        for designation in Self::SHARED {
            for player in self.having(designation).in_seat_order() {
                to.give(designation, player);
            }
        }
        let day_night = self.game.to_u64() & Self::DAY_NIGHT_MASK;
        to.game = PlayerMarks::<M>::word(day_night);
        for (i, &place) in self.dungeons.iter().enumerate() {
            let player = Seat::ALL[i];
            let speed = self.speed(player);
            if speed != 0 {
                let shift = PlayerMarks::<M>::speed_shift(player);
                to.game = PlayerMarks::<M>::word(to.game.to_u64() | (u64::from(speed) << shift));
            }
            if place != DungeonPlace::default() {
                to.dungeons[i] = place;
            }
        }
        to
    }

    /// The `holders` and `game` bytes, for the test that pins their layout.
    #[cfg(test)]
    pub(crate) fn bytes(&self) -> [u8; 2] {
        [
            self.holders.to_u8_saturating(),
            self.game.to_u8_saturating(),
        ]
    }

    /// Whether nothing is held: what every game without the capability keeps.
    #[inline]
    pub(crate) fn is_empty(&self) -> bool {
        *self == PlayerMarks::default()
    }

    /// Its invariants: empty in a game whose table lacks the capability, no place in a
    /// dungeon in a game with none, neither day nor night in a game with no card of day and
    /// night, and no speed in a game with no card that gives one.
    pub(crate) fn check(&self, t: &GameTable) -> Result<(), Violation> {
        check(
            self.is_empty() || t.can(Capability::PlayerMarks),
            "a player designation in a game with no card that gives one",
            None,
        )?;
        check(
            t.can(Capability::Dungeons)
                || self.dungeons.iter().all(|p| *p == DungeonPlace::default()),
            "a place in a dungeon in a game with no dungeon card",
            None,
        )?;
        check(
            t.can(Capability::DayNight) || self.day_night() == DayNight::Neither,
            "day or night in a game with no card of day and night",
            None,
        )?;
        check(
            t.can(Capability::Speed)
                || Seat::ALL
                    .into_iter()
                    .take(L::Slot::PLAYERS)
                    .all(|p| self.speed(p) == 0),
            "a speed in a game with no card that gives one",
            None,
        )
    }
}

impl<L: Layout> State<L> {
    /// The player who holds `designation`, if any: the monarch, or the player who has the
    /// initiative.
    #[inline]
    pub fn holder(&self, designation: PlayerDesignation) -> Option<Seat> {
        self.player_marks.holder(designation)
    }

    /// Whether this player has the designation, including those multiple players can have.
    #[inline]
    pub fn holds_designation(&self, player: Seat, designation: PlayerDesignation) -> bool {
        match designation {
            PlayerDesignation::CitysBlessing | PlayerDesignation::EnduringStory => {
                self.player_marks.having(designation).contains(player)
            }
            PlayerDesignation::Monarch | PlayerDesignation::Initiative => {
                self.holder(designation) == Some(player)
            }
        }
    }

    /// Whether every player in the game has the designation.
    #[inline]
    pub fn all_hold(&self, designation: PlayerDesignation) -> bool {
        match designation {
            PlayerDesignation::CitysBlessing | PlayerDesignation::EnduringStory => {
                self.player_marks.having(designation) == self.players()
            }
            PlayerDesignation::Monarch | PlayerDesignation::Initiative => self
                .players()
                .sole()
                .is_some_and(|player| self.holds_designation(player, designation)),
        }
    }

    /// Whether it is day or night, or neither (see CR 732.1). Always neither in a game with
    /// no card of day and night.
    #[inline]
    pub fn day_night(&self) -> DayNight {
        self.player_marks.day_night()
    }

    /// Makes it day or night (see CR 732.2). Nothing is written in a game whose table lacks
    /// [`Capability::DayNight`], so such a game keeps neither.
    #[cold]
    #[inline(never)]
    pub fn set_day_night(&mut self, t: &GameTable, day_night: DayNight) {
        if t.can(Capability::DayNight) {
            self.player_marks.set_day_night(day_night);
        }
    }

    /// `player`'s speed, from 0 (they have none; see CR 702.179b) to 4. Always 0 in a game with no
    /// card that gives a player speed.
    #[inline]
    pub fn speed(&self, player: Seat) -> u8 {
        self.player_marks.speed(player)
    }

    /// Sets `player`'s speed, from 0 to 4 (see CR 702.179). Nothing is written in a game whose
    /// table lacks [`Capability::Speed`], so every player there keeps none. A max speed
    /// ability and a static ability that reads a speed depend on it, so the layers read again.
    /// Returns the event of the change, for the sink, or `None` where the speed stays as it was.
    #[cold]
    #[inline(never)]
    pub fn set_speed(&mut self, t: &GameTable, player: Seat, speed: u8) -> Option<Event<L>> {
        if !t.can(Capability::Speed) || self.player_marks.speed(player) == speed {
            return None;
        }
        self.player_marks.set_speed(player, speed);
        self.flags.derived_dirty = true;
        Some(Event::SpeedChanged { player, speed })
    }

    /// Where `player` is in a dungeon.
    #[inline]
    pub fn dungeon_place(&self, player: Seat) -> DungeonPlace {
        self.player_marks.dungeons[player.index()]
    }

    /// `player` brings dungeon number `dungeon` (from 1, `GameTable::dungeon`) into the
    /// command zone, with their venture marker on its topmost room, the first. They have no
    /// dungeon there ([CR 309.3]): "A player can own only one dungeon card in the command
    /// zone at a time, and they can't bring a dungeon card into the game if a dungeon card
    /// they own is in the command zone."
    ///
    /// [CR 309.3]: https://yawgatog.com/resources/magic-rules/#R3093
    #[cold]
    #[inline(never)]
    pub fn enter_dungeon(&mut self, player: Seat, dungeon: u8) {
        let place = &mut self.player_marks.dungeons[player.index()];
        assert!(
            (1..=7).contains(&dungeon),
            "dungeon number fits in three bits"
        );
        debug_assert_eq!(place.dungeon(), 0, "one dungeon at a time");
        place.place = dungeon << 5;
    }

    /// `player` moves their venture marker onto the room `room` of their dungeon, by its place
    /// among the dungeon's rooms.
    #[cold]
    #[inline(never)]
    pub fn move_venture_marker(&mut self, player: Seat, room: u8) {
        let place = &mut self.player_marks.dungeons[player.index()];
        debug_assert_ne!(place.dungeon(), 0, "a venture marker on a dungeon");
        assert!(room < 32, "room number fits in five bits");
        place.place = (place.place & !31) | room;
    }

    /// `player`'s dungeon leaves the game, and they have completed one more dungeon. A count
    /// past what a byte holds is [`Full`], though no game completes 255 dungeons: each takes
    /// at least four ventures. A static ability may count the dungeons they have completed
    /// ([`vellum_card::Amount::CompletedDungeonsDistinct`]), so the layers read again.
    #[cold]
    #[inline(never)]
    pub fn complete_dungeon(&mut self, player: Seat) -> Result<(), Full> {
        let place = &mut self.player_marks.dungeons[player.index()];
        let dungeon = place.dungeon();
        debug_assert_ne!(dungeon, 0, "a dungeon to complete");
        place.completed = place.completed.checked_add(1).ok_or(Full::here())?;
        place.completed_mask |= 1 << (dungeon - 1);
        place.place = 0;
        self.flags.derived_dirty = true;
        Ok(())
    }

    /// A player takes the initiative even if they already had it (see CR 727.5). The monarch does
    /// not become the monarch again (see [CR 603.2e](https://yawgatog.com/resources/magic-rules/#R6032e)):
    /// "Some trigger events use the word “becomes” (for example, “becomes attached” or “becomes
    /// blocked”). These trigger only at the time the named event happens—they don’t trigger if that
    /// state already exists or retrigger if it persists." They receive
    /// the city’s blessing only once ([CR 702.131c](https://yawgatog.com/resources/magic-rules/#R702131c)):
    /// "Any number of players may have the city’s blessing at the same time." An enduring story
    /// is the same ([CR 702.195b](https://yawgatog.com/resources/magic-rules/#R702195b)): "Any
    /// number of players may have the enduring story designation at the same time."
    ///
    /// [CR 726.3](https://yawgatog.com/resources/magic-rules/#R7263): "Only one player can be
    /// the monarch at a time. As a player becomes the monarch, the current monarch ceases to
    /// be the monarch."
    ///
    /// [CR 727.3](https://yawgatog.com/resources/magic-rules/#R7273): "Only one player can have
    /// the initiative at a time. As a player takes the initiative, the player who currently
    /// has the initiative ceases to have it."
    #[cold]
    #[inline(never)]
    pub fn take_designation(
        &mut self,
        player: Seat,
        designation: PlayerDesignation,
    ) -> Option<Event<L>> {
        if designation == PlayerDesignation::Monarch && self.holds_designation(player, designation)
        {
            return None;
        }
        if designation.is_exclusive() {
            self.player_marks.set_holder(designation, Some(player));
            self.end_uncrowned();
        } else {
            if self.holds_designation(player, designation) {
                return None;
            }
            self.player_marks.give(designation, player);
            // CR 702.131d: "After a player gets the city's blessing, continuous effects are reapplied".
            // CR 702.195c says it of an enduring story.
            self.flags.derived_dirty = true;
        }
        Some(Event::DesignationTaken {
            player,
            designation,
        })
    }

    /// Marks the layer results stale as the monarch changes, in a game with a card whose static
    /// ability asks who that is ([CR 726.3]): "As a player becomes the monarch, the current monarch
    /// ceases to be the monarch." One test in any other game.
    ///
    /// [CR 726.3]: https://yawgatog.com/resources/magic-rules/#R7263
    #[inline]
    pub fn crown_moved(&mut self, t: &GameTable) {
        if t.can(Capability::LayersReadMonarch) {
            self.flags.derived_dirty = true;
        }
    }

    /// The players in `leaving` leave the game: each designation one of them holds passes to
    /// the active player, or, if the active player is leaving too, to the next player in turn
    /// order who stays. The monarch passes over the players in `uncrownable`, who can't become
    /// it. With nobody left, nobody holds it. Returns the events of the designations taken.
    ///
    /// [CR 726.4](https://yawgatog.com/resources/magic-rules/#R7264): "If the monarch leaves
    /// the game, the active player becomes the monarch at the same time as that player leaves
    /// the game. If the active player is leaving the game or if there is no active player, the
    /// next player in turn order who can become the monarch becomes the monarch. If no player
    /// still in the game can become the monarch, the game continues with no monarch."
    ///
    /// [CR 727.4](https://yawgatog.com/resources/magic-rules/#R7274): "If the player who has
    /// the initiative leaves the game, the active player takes the initiative at the same time
    /// that player leaves the game. If the active player is leaving the game or if there is no
    /// active player, the next player in turn order takes the initiative."
    #[cold]
    #[inline(never)]
    pub fn designations_leave(
        &mut self,
        leaving: PlayerSet,
        uncrownable: PlayerSet,
    ) -> [Option<Event<L>>; PlayerDesignation::ALL.len()] {
        let mut staying = self.players();
        for player in leaving.in_seat_order() {
            staying.remove(player);
        }
        for player in leaving.in_seat_order() {
            self.player_marks.forget(player);
        }
        PlayerDesignation::ALL.map(|designation| {
            if !designation.is_exclusive()
                || !self
                    .holder(designation)
                    .is_some_and(|p| leaving.contains(p))
            {
                return None;
            }
            let heir = self.players_in_turn_order(staying).find(|&player| {
                designation != PlayerDesignation::Monarch || !uncrownable.contains(player)
            });
            self.player_marks.set_holder(designation, heir);
            self.end_uncrowned();
            heir.map(|player| Event::DesignationTaken {
                player,
                designation,
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_store_is_eight_bytes() {
        assert_eq!(size_of::<PlayerMarks>(), 8);
        assert_eq!(size_of::<DungeonPlace>(), 3);
    }

    /// Each field keeps what was written to it and leaves the others as they were.
    #[test]
    fn every_field_round_trips() {
        let mut marks = PlayerMarks::<Small>::default();
        marks.set_holder(PlayerDesignation::Monarch, Some(Seat::P1));
        marks.set_holder(PlayerDesignation::Initiative, Some(Seat::P0));
        marks.give(PlayerDesignation::CitysBlessing, Seat::P1);
        marks.give(PlayerDesignation::EnduringStory, Seat::P0);
        marks.set_day_night(DayNight::Night);
        marks.set_speed(Seat::P0, 4);
        marks.set_speed(Seat::P1, 3);
        marks.dungeons[Seat::P0.index()].place = 2 << 5;
        assert_eq!(marks.holder(PlayerDesignation::Monarch), Some(Seat::P1));
        assert_eq!(marks.holder(PlayerDesignation::Initiative), Some(Seat::P0));
        let having = |marks: &PlayerMarks, designation| marks.having(designation);
        assert_eq!(
            having(&marks, PlayerDesignation::CitysBlessing),
            PlayerSet::only(Seat::P1)
        );
        assert_eq!(
            having(&marks, PlayerDesignation::EnduringStory),
            PlayerSet::only(Seat::P0)
        );
        assert_eq!(marks.day_night(), DayNight::Night);
        assert_eq!((marks.speed(Seat::P0), marks.speed(Seat::P1)), (4, 3));
        assert_eq!(marks.dungeons[Seat::P0.index()].dungeon(), 2);

        marks.set_holder(PlayerDesignation::Monarch, None);
        marks.forget(Seat::P1);
        marks.give(PlayerDesignation::CitysBlessing, Seat::P0);
        marks.give(PlayerDesignation::EnduringStory, Seat::P1);
        marks.set_day_night(DayNight::Day);
        marks.set_speed(Seat::P0, 1);
        assert_eq!(marks.holder(PlayerDesignation::Monarch), None);
        assert_eq!(marks.holder(PlayerDesignation::Initiative), Some(Seat::P0));
        assert_eq!(
            having(&marks, PlayerDesignation::CitysBlessing),
            PlayerSet::only(Seat::P0)
        );
        assert_eq!(
            having(&marks, PlayerDesignation::EnduringStory),
            PlayerSet::only(Seat::P0).union(PlayerSet::only(Seat::P1))
        );
        let large = marks.relayout::<crate::Large>();
        for designation in PlayerMarks::<Small>::SHARED {
            assert_eq!(large.having(designation), marks.having(designation));
        }
        assert_eq!(marks.day_night(), DayNight::Day);
        assert_eq!((marks.speed(Seat::P0), marks.speed(Seat::P1)), (1, 3));

        marks.set_holder(PlayerDesignation::Initiative, None);
        marks.forget(Seat::P0);
        marks.forget(Seat::P1);
        marks.set_day_night(DayNight::Neither);
        marks.set_speed(Seat::P0, 0);
        marks.set_speed(Seat::P1, 0);
        marks.dungeons[Seat::P0.index()] = DungeonPlace::default();
        assert!(marks.is_empty());
    }

    /// A store with no day, night or speed hashes as it did before they were kept: the
    /// designations, the city's blessing and an enduring story while someone has them, and the dungeons.
    #[test]
    fn a_store_without_game_marks_hashes_as_before() {
        use std::collections::hash_map::DefaultHasher;
        let mut marks = PlayerMarks::<Small>::default();
        marks.set_holder(PlayerDesignation::Monarch, Some(Seat::P0));
        let mut h = DefaultHasher::new();
        marks.hash(&mut h);
        let mut old = DefaultHasher::new();
        [Some(Seat::P0), None].hash(&mut old);
        marks.dungeons.hash(&mut old);
        assert_eq!(h.finish(), old.finish());
    }
}
