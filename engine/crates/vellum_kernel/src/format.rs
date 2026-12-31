//! Rules that define a game's format. The rules engine applies them.
//!
//! Implements: CR 806.2b, CR 903.2

use std::hash::{Hash, Hasher};

use vellum_card::TurnStep;
pub use vellum_card::{TeamHands, TeamRules};

use crate::decision::Outcome;
use crate::ids::Seat;
use crate::player_set::PlayerSet;

/// What a check of a format's rules returns: why it refuses them, if it does.
type Refusal = Result<(), &'static str>;

/// Returns `$reason` as the refusal unless `$holds`. A `const fn` can't return for its caller,
/// and `?` is not allowed in one.
macro_rules! require {
    ($holds:expr, $reason:expr $(,)?) => {
        if !$holds {
            return Err($reason);
        }
    };
}

/// Returns the refusal of another check, as `?` would.
macro_rules! accept {
    ($check:expr) => {
        if let Err(reason) = $check {
            return Err(reason);
        }
    };
}

mod teams;

/// The variable rules of a mode. A game keeps the checked value on its table.
/// Rules shared by all modes stay constants in the accessors on [`Format`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FormatRules {
    pub zones: ZoneRule,
    pub mulligan: Mulligan,
    pub seats: SeatRange,
    pub starting_life: StartingLife,
    pub decks: DeckRoles,
    /// The minimum for a variable-size deck. An exact size is checked by the mode.
    pub minimum_deck: Option<u16>,
    /// Includes the single outside card in a mode with a companion list.
    pub maximum_sideboard: u8,
    /// The damage from a single commander that causes a loss.
    pub commander_damage: Option<u8>,
    /// The number of poison counters that causes a loss.
    pub poison: u8,
    pub starts: StartingPlayer,
    pub teams: Teams,
}

/// The life total each player begins the game with ([`Format::starting_life`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StartingLife {
    /// The same for every player.
    Each(i16),
    /// One for each seat. Entries past the last seat are ignored.
    BySeat([i16; Seat::MAX]),
}

/// The orders in which the table can assign game indices to the lists.
/// A companion occupies the sideboard's place.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DeckRoles {
    Library,
    LibraryAndSideboard,
    SharedLibrary,
    CommanderAndLibrary,
    CommanderLibraryAndCompanion,
}

/// A checked set of rules. The state copies zone sharing at the deal. Only layouts
/// with a command zone need the commander damage limit during play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Format(FormatRules);

impl Hash for Format {
    fn hash<H: Hasher>(&self, h: &mut H) {
        // Existing table hashes contain just the old format byte. Compare by value
        // so that a mode rebuilding the same rules keeps the same hash.
        match *self {
            Self::CONSTRUCTED => 0_u8.hash(h),
            format if format == Self::shared_deck() => 1_u8.hash(h),
            format if format == Self::commander() => 2_u8.hash(h),
            Self(rules) => {
                3_u8.hash(h);
                rules.hash(h);
            }
        }
    }
}

/// Whether each player has their own library and graveyard ([`Format::zones`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ZoneRule {
    /// Each player has their own library, hand and graveyard (see CR 400.1).
    PerPlayer,
    /// The players share one library and one graveyard, and each has their own hand.
    SharedLibraryAndGraveyard,
}

/// How cards are dealt when several players draw at the same time
/// ([`Format::simultaneous_draws`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SimultaneousDraws {
    /// Each player draws from their own library (see CR 101.4).
    Together,
    /// From a shared library, one card at a time to each player in turn, starting with the
    /// active player.
    OneAtATimeFromActivePlayer,
}

/// How many seats a game of a format may have, from `min` to `max` ([`Format::seats`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SeatRange {
    pub min: u8,
    pub max: u8,
}

impl SeatRange {
    /// Whether a game of `seats` seats is allowed.
    pub const fn contains(self, seats: usize) -> bool {
        seats >= self.min as usize && seats <= self.max as usize
    }
}

/// How seats are grouped into sides.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Teams {
    /// Everyone plays alone: each player is a team of one.
    None,
    Of(TeamRules),
}

/// How the player who takes the first turn is found.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StartingPlayer {
    /// A random player chooses to play first or to draw first (see CR 103.1).
    PlayOrDraw,
    /// The middle player of a random team (see CR 808.4, and see CR 809.4).
    MiddleOfRandomTeam,
    /// Always this seat, or its team (see CR 103.1b).
    Seat(Seat),
}

/// How players replace their opening hands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mulligan {
    London,
    /// The London mulligan, and before a player's first regular mulligan a free one: a
    /// player whose hand has fewer than two land cards or fewer than two nonland cards may
    /// reveal it and draw seven again, putting nothing on the bottom for it.
    LondonWithFreeRedraw,
}

/// Who skips the draw on their first turn ([`Format::first_draw`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FirstDraw {
    /// The starting player skips the draw step of their first turn, as in a game of two, or the
    /// starting team its own.
    SkippedByStartingPlayer,
    /// Nobody skips it, as in a multiplayer game.
    NobodySkips,
}

/// How a card list is used when setting up the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeckRole {
    Library,
    Sideboard,
    /// The first list is the one library both players draw from, and there is no other.
    SharedLibrary,
    /// Each seat's commander (see CR 903.3), a list of one card, or of two that a partner
    /// ability pairs (see CR 702.124a). They start outside the game, apart from the library.
    Commander,
    /// Each seat's companion, if it has one: a list of at most one card with a companion
    /// ability, which starts outside the game in the sideboard's place (see CR 702.139a).
    Companion,
    /// Each seat's Attraction deck, if it has one (see CR 718.2). It is optional in every format
    /// and no part of the deck, so [`Format::decks`] never lists it: a game takes it as
    /// [`Supplement::attractions`].
    Attractions,
    /// Each seat's sticker sheets, if it has any (see CR 123.2). Optional and apart from the
    /// deck as [`DeckRole::Attractions`] is: a game takes them as [`Supplement::sheets`].
    StickerSheets,
}

pub use vellum_card::{AttractionPrint, SheetId, Supplement};

/// The format's state-based loss conditions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Losses {
    /// At or below this life total, the player loses.
    pub life: i16,
    /// Attempting to draw from an empty library causes a loss.
    pub empty_library: bool,
    /// At or above this many poison counters, the player loses.
    pub poison: u8,
    /// At or above this much combat damage dealt to a player by one commander over the game,
    /// the player loses; `None` in a format without commanders.
    pub commander_damage: Option<u8>,
}

impl Format {
    /// A mode can declare its rules in a constant. The shared deal seats exactly
    /// two players. Commander lists require a command zone and a loss threshold.
    ///
    /// # Panics
    ///
    /// Invalid ranges, incompatible roles and limits fail at constant evaluation.
    pub const fn new(rules: FormatRules) -> Self {
        match Self::checked(rules) {
            Ok(format) => format,
            Err(reason) => panic!("{}", reason),
        }
    }

    /// The format of `rules` that a program reads as it runs, such as a saved game's, or why
    /// [`Format::new`] would refuse them.
    pub const fn checked(rules: FormatRules) -> Result<Self, &'static str> {
        let SeatRange { min, max } = rules.seats;
        require!(
            min >= 2 && min <= max && max as usize <= Seat::MAX,
            "invalid seat range"
        );
        accept!(teams::check_starting_life(&rules));
        accept!(teams::check_starting_player(&rules));
        accept!(teams::check(&rules));
        require!(rules.poison > 0, "the poison limit must be positive");
        require!(
            !matches!(rules.minimum_deck, Some(0)),
            "a deck minimum must be positive"
        );
        let shared = matches!(rules.zones, ZoneRule::SharedLibraryAndGraveyard);
        require!(!shared || max == 2, "a shared library requires two seats");
        require!(
            shared == matches!(rules.decks, DeckRoles::SharedLibrary),
            "incompatible library role"
        );
        let commanders = matches!(
            rules.decks,
            DeckRoles::CommanderAndLibrary | DeckRoles::CommanderLibraryAndCompanion
        );
        require!(
            commanders == rules.commander_damage.is_some(),
            "incompatible commander role"
        );
        require!(
            !matches!(rules.commander_damage, Some(0)),
            "commander damage must be positive"
        );
        let outside = rules.maximum_sideboard;
        let valid = match rules.decks {
            DeckRoles::LibraryAndSideboard => {
                outside > 0 && outside as usize <= Self::MAX_SIDEBOARD
            }
            DeckRoles::CommanderLibraryAndCompanion => outside == 1,
            DeckRoles::Library | DeckRoles::SharedLibrary | DeckRoles::CommanderAndLibrary => {
                outside == 0
            }
        };
        require!(valid, "incompatible sideboard limit");
        Ok(Self(rules))
    }

    /// The choices a mode may reuse when defining another format.
    pub const fn rules(self) -> FormatRules {
        self.0
    }

    pub const CONSTRUCTED: Self = Self::constructed();

    /// Per-player libraries with sideboards and a sixty-card minimum.
    pub const fn constructed() -> Self {
        Self::new(FormatRules {
            zones: ZoneRule::PerPlayer,
            mulligan: Mulligan::London,
            seats: SeatRange {
                min: 2,
                max: Seat::P5.get() + 1,
            },
            starting_life: StartingLife::Each(20),
            decks: DeckRoles::LibraryAndSideboard,
            minimum_deck: Some(60),
            maximum_sideboard: 15,
            commander_damage: None,
            poison: 10,
            starts: StartingPlayer::PlayOrDraw,
            teams: Teams::None,
        })
    }

    /// Both players draw from one shared library and share one graveyard, by the rules
    /// Wizards of the Coast published with the format's Secret Lair deck (magic.wizards.com,
    /// 2026-03-15): "Players have a shared library and graveyard."
    pub const fn shared_deck() -> Self {
        Self::new(FormatRules {
            zones: ZoneRule::SharedLibraryAndGraveyard,
            mulligan: Mulligan::LondonWithFreeRedraw,
            seats: SeatRange { min: 2, max: 2 },
            starting_life: StartingLife::Each(20),
            decks: DeckRoles::SharedLibrary,
            minimum_deck: None,
            maximum_sideboard: 0,
            commander_damage: None,
            poison: 10,
            starts: StartingPlayer::PlayOrDraw,
            teams: Teams::None,
        })
    }

    /// Commander (see [CR 903.1]): "each deck is led by a legendary creature designated as that
    /// deck’s commander." A game seats two to six.
    ///
    /// A Commander game of more than two players is a Free-for-All game ([CR 903.2]): "A
    /// Commander game may be a two-player game or a multiplayer game. The default multiplayer
    /// setup is the Free-for-All variant with the attack multiple players option and without the
    /// limited range of influence option." The options are the defaults of [CR 806.2b]: "Exactly
    /// one of the attack left, attack right, and attack multiple players options must be used."
    /// Attack multiple players is the only attack option the kernel has
    /// ([`State::defending_players`](crate::state::State::defending_players)), and no range of
    /// influence limits any rule.
    ///
    /// [CR 903.1]: https://yawgatog.com/resources/magic-rules/#R9031
    /// [CR 903.2]: https://yawgatog.com/resources/magic-rules/#R9032
    /// [CR 806.2b]: https://yawgatog.com/resources/magic-rules/#R8062b
    pub const fn commander() -> Self {
        Self::new(FormatRules {
            zones: ZoneRule::PerPlayer,
            mulligan: Mulligan::London,
            seats: SeatRange {
                min: 2,
                max: Seat::P5.get() + 1,
            },
            starting_life: StartingLife::Each(40),
            decks: DeckRoles::CommanderLibraryAndCompanion,
            minimum_deck: None,
            maximum_sideboard: 1,
            commander_damage: Some(21),
            poison: 10,
            starts: StartingPlayer::PlayOrDraw,
            teams: Teams::None,
        })
    }

    /// Whether the players share a library and a graveyard. See [CR 400.1]: "Each player has
    /// their own library, hand, and graveyard." The shared-deck format changes that: "Players
    /// have a shared library and graveyard. Anything referring to 'your' graveyard or library
    /// is referencing the shared zone."
    ///
    /// [CR 400.1]: https://yawgatog.com/resources/magic-rules/#R4001
    #[inline]
    pub const fn zones(self) -> ZoneRule {
        self.0.zones
    }

    /// Ante needs cards with individual owners, so it is unavailable with a shared library.
    pub const fn allows_ante(self) -> bool {
        !matches!(self.zones(), ZoneRule::SharedLibraryAndGraveyard)
    }

    /// How cards are dealt when players draw at the same time. See [CR 101.4]: "If multiple
    /// players would make choices and/or take actions at the same time, the active player
    /// ... makes any choices required, then the next player in turn order". The shared-deck
    /// format: "Whenever multiple players are drawing cards simultaneously, they are dealt
    /// one at a time, starting with the active player".
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    #[inline]
    pub const fn simultaneous_draws(self) -> SimultaneousDraws {
        match self.zones() {
            ZoneRule::SharedLibraryAndGraveyard => SimultaneousDraws::OneAtATimeFromActivePlayer,
            ZoneRule::PerPlayer => SimultaneousDraws::Together,
        }
    }

    /// How many players a game may seat. A constructed or Commander game may be a multiplayer
    /// one, up to the most a game seats ([`Seat::MAX`]) (see [CR 100.1b]: "A multiplayer game
    /// is a game that begins with more than two players."). The shared-deck format is a game
    /// of two.
    ///
    /// [CR 100.1b]: https://yawgatog.com/resources/magic-rules/#R1001b
    #[inline]
    pub const fn seats(self) -> SeatRange {
        self.0.seats
    }

    pub const fn teams(self) -> Teams {
        self.0.teams
    }

    /// This format played between the teams of `teams` by `seats` players, with its other rules
    /// unchanged.
    ///
    /// # Panics
    ///
    /// As [`Format::new`] does, on teams it refuses or a number of seats the format doesn't allow.
    #[must_use]
    pub const fn with_teams(self, seats: u8, teams: TeamRules) -> Self {
        assert!(
            self.0.seats.contains(seats as usize),
            "the format doesn't allow this many seats"
        );
        let mut rules = self.0;
        rules.seats = SeatRange {
            min: seats,
            max: seats,
        };
        rules.teams = Teams::Of(teams);
        Self::new(rules)
    }

    /// The life total `player` begins the game with. See [CR 103.4]: "Each player begins the game
    /// with a starting life total of 20. Some variant games have different starting life totals."
    /// One may differ by seat (see [CR 904.5]): "The archenemy's starting life total is 40.
    /// Each other player's starting life total is 20."
    ///
    /// A Commander game starts at 40 (see [CR 903.7]): "each player sets their life total to
    /// 40 and draws a hand of seven cards."
    ///
    /// [CR 103.4]: https://yawgatog.com/resources/magic-rules/#R1034
    /// [CR 903.7]: https://yawgatog.com/resources/magic-rules/#R9037
    /// [CR 904.5]: https://yawgatog.com/resources/magic-rules/#R9045
    #[inline]
    pub const fn starting_life(self, player: Seat) -> i16 {
        match self.0.starting_life {
            StartingLife::Each(life) => life,
            StartingLife::BySeat(lives) => lives[player.index()],
        }
    }

    /// See [CR 103.5]: "Each player draws a number of cards equal to their starting hand
    /// size, which is normally seven."
    ///
    /// [CR 103.5]: https://yawgatog.com/resources/magic-rules/#R1035
    #[inline]
    pub const fn opening_hand(self) -> u8 {
        7
    }

    /// The hand size to reduce to during cleanup (see [CR 514.1]), "normally seven".
    ///
    /// [CR 514.1]: https://yawgatog.com/resources/magic-rules/#R5141
    #[inline]
    pub const fn maximum_hand(self) -> u32 {
        7
    }

    /// See [CR 305.2]: "A player can normally play one land during their turn".
    ///
    /// [CR 305.2]: https://yawgatog.com/resources/magic-rules/#R3052
    #[inline]
    pub const fn lands_each_turn(self) -> u8 {
        1
    }

    /// See [CR 103.1]: "At the start of a game, the players determine which one of them
    /// will choose who takes the first turn."
    ///
    /// [CR 103.1]: https://yawgatog.com/resources/magic-rules/#R1031
    #[inline]
    pub const fn starting_player(self) -> StartingPlayer {
        self.0.starts
    }

    /// See [CR 103.5]: "To take a mulligan, a player shuffles the cards in their hand back
    /// into their library, draws a new hand of cards equal to their starting hand size".
    ///
    /// The shared-deck format adds: "When taking mulligans, if a player draws a hand with
    /// less than two lands or spells, that player may reveal the hand and take a free
    /// mulligan. This no longer applies once that player has taken a regular mulligan."
    ///
    /// [CR 103.5]: https://yawgatog.com/resources/magic-rules/#R1035
    #[inline]
    pub const fn mulligan(self) -> Mulligan {
        self.0.mulligan
    }

    /// Who skips their first draw in a game dealt to `seats` seats. See [CR 103.8a]: "In a two-player game, the player who plays first skips the draw step
    /// (see rule 504, “Draw Step”) of their first turn." See [CR 103.8c]: "In all other
    /// multiplayer games, no player skips the draw step of their first turn."
    ///
    /// A format between teams may have the starting team skip it (see [CR 103.8b]): "the team who
    /// plays first skips the draw step of their first turn."
    ///
    /// [CR 103.8a]: https://yawgatog.com/resources/magic-rules/#R1038a
    /// [CR 103.8b]: https://yawgatog.com/resources/magic-rules/#R1038b
    /// [CR 103.8c]: https://yawgatog.com/resources/magic-rules/#R1038c
    #[inline]
    pub const fn first_draw(self, seats: u8) -> FirstDraw {
        if seats <= 2 {
            return FirstDraw::SkippedByStartingPlayer;
        }
        match self.0.teams {
            Teams::Of(TeamRules {
                first_team_skips_draw: true,
                ..
            }) => FirstDraw::SkippedByStartingPlayer,
            Teams::Of(_) | Teams::None => FirstDraw::NobodySkips,
        }
    }

    /// Steps in order, including the optional first-strike damage step
    /// (see [CR 500.1]: "The beginning, combat, and ending phases are further broken down
    /// into steps, which proceed in order.").
    ///
    /// [CR 500.1]: https://yawgatog.com/resources/magic-rules/#R5001
    #[inline]
    pub const fn turn(self) -> &'static [TurnStep] {
        &TurnStep::ALL
    }

    /// The deck supplies the library at setup. A constructed sideboard is a separate list
    /// (see [CR 100.4a]: "The four-card limit (see rule 100.2a) applies to the combined deck
    /// and sideboard.").
    ///
    /// The shared-deck format has one list, the shared library, and no sideboard.
    ///
    /// A Commander game has each seat's commander, then its library (see [CR 903.3]: "Each
    /// deck has a legendary card designated as its commander."), then its companion, and no
    /// sideboard.
    ///
    /// See [CR 702.139a]: "Companion is a keyword ability that functions outside the game."
    ///
    /// [CR 100.4a]: https://yawgatog.com/resources/magic-rules/#R1004a
    /// [CR 702.139a]: https://yawgatog.com/resources/magic-rules/#R702139a
    /// [CR 903.3]: https://yawgatog.com/resources/magic-rules/#R9033
    pub const fn decks(self) -> &'static [DeckRole] {
        match self.0.decks {
            DeckRoles::Library => &[DeckRole::Library],
            DeckRoles::LibraryAndSideboard => &[DeckRole::Library, DeckRole::Sideboard],
            DeckRoles::SharedLibrary => &[DeckRole::SharedLibrary],
            DeckRoles::CommanderAndLibrary => &[DeckRole::Commander, DeckRole::Library],
            DeckRoles::CommanderLibraryAndCompanion => {
                &[DeckRole::Commander, DeckRole::Library, DeckRole::Companion]
            }
        }
    }

    /// The fewest cards a deck of the format may have, where a player may play more
    /// (see [CR 100.2a]): "In constructed play (a way of playing in which each player creates their own
    /// deck ahead of time), each deck has a minimum deck size of 60 cards."
    ///
    /// None where the rules set a deck's exact size, as they do for Commander (see [CR 903.5a]:
    /// "Each deck must contain exactly 100 cards, including its commander."), and for the shared
    /// deck of the shared-deck format, which is no player's own.
    ///
    /// [CR 100.2a]: https://yawgatog.com/resources/magic-rules/#R1002a
    /// [CR 903.5a]: https://yawgatog.com/resources/magic-rules/#R9035a
    pub const fn minimum_deck(self) -> Option<usize> {
        match self.0.minimum_deck {
            Some(n) => Some(n as usize),
            None => None,
        }
    }

    /// Upper bound on sideboard size across formats, for stack-allocated determinization buffers.
    pub const MAX_SIDEBOARD: usize = 15;

    /// See [CR 100.4a]: "In constructed play, a sideboard may contain no more than fifteen cards."
    ///
    /// The shared-deck format has no sideboard, and neither does Commander (see [CR 903.5f]):
    /// "Commander games do not use sideboards." A Commander seat's list holds only its
    /// companion ([`DeckRole::Companion`]), one card from outside the game.
    ///
    /// [CR 100.4a]: https://yawgatog.com/resources/magic-rules/#R1004a
    /// [CR 903.5f]: https://yawgatog.com/resources/magic-rules/#R9035f
    pub const fn maximum_sideboard(self) -> usize {
        self.0.maximum_sideboard as usize
    }

    /// See [CR 704.5a]: "If a player has 0 or less life, that player loses the game."
    /// See [CR 704.5b]: "If a player attempted to draw a card from a library with no cards
    /// in it since the last time state-based actions were checked, that player loses the game."
    /// See [CR 704.5c]: "If a player has ten or more poison counters, that player loses the
    /// game." A format sets another number of poison counters (see [CR 704.6b]): "if a team has
    /// fifteen or more poison counters, that team loses the game."
    /// In a Commander game, see [CR 704.6c]: "a player who’s been dealt 21 or more combat
    /// damage by the same commander over the course of the game loses the game."
    ///
    /// [CR 704.5a]: https://yawgatog.com/resources/magic-rules/#R7045a
    /// [CR 704.5b]: https://yawgatog.com/resources/magic-rules/#R7045b
    /// [CR 704.5c]: https://yawgatog.com/resources/magic-rules/#R7045c
    /// [CR 704.6b]: https://yawgatog.com/resources/magic-rules/#R7046b
    /// [CR 704.6c]: https://yawgatog.com/resources/magic-rules/#R7046c
    #[inline]
    pub const fn losses(self) -> Losses {
        Losses {
            life: 0,
            empty_library: true,
            poison: self.0.poison,
            commander_damage: self.0.commander_damage,
        }
    }

    /// The result after a loss if at most one side is left, `remaining` being the players
    /// still in the game who do not lose now (`State::players`, which leaves out those who
    /// left earlier): none while more than one side is, and the game goes on without the
    /// losers. Each seat is its own side, in a format between teams too (see [CR 104.2a]: "A player still in the game wins the game if that
    /// player's opponents have all left the game."). No remaining side means a draw
    /// (see [CR 104.4a]: "If all the players remaining in a game lose simultaneously, the
    /// game is a draw.").
    ///
    /// [CR 104.2a]: https://yawgatog.com/resources/magic-rules/#R1042a
    /// [CR 104.4a]: https://yawgatog.com/resources/magic-rules/#R1044a
    #[inline]
    pub fn outcome_after_loss(self, remaining: PlayerSet) -> Option<Outcome> {
        debug_assert!(remaining.count() < u32::from(self.seats().max));
        match self.teams() {
            Teams::None | Teams::Of(_) => {
                if remaining.count() > 1 {
                    return None;
                }
                Some(remaining.sole().map_or(Outcome::Draw, Outcome::Win))
            }
        }
    }
}

#[cfg(test)]
#[path = "format/tests/fixtures.rs"]
pub(crate) mod fixtures;
#[cfg(test)]
mod tests;
