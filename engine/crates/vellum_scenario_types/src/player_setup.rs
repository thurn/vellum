//! One player's part of a scenario's setup.

use vellum_card::Seat;

use crate::{Counters, FILLER_LIBRARY, Permanent, Scenario};

/// One player's part of the setup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerSetup {
    pub life: i16,
    /// The player's speed, 0 for none (CR 702.179b). A game with a speed must have a card
    /// that gives one.
    pub speed: u8,
    /// Starting counters on this player, one entry per kind.
    pub counters: &'static [Counters],
    pub hand: &'static [&'static str],
    /// Untapped permanents with nothing else to say about them, by card name: lands, mostly.
    /// They come before `permanents` on the battlefield.
    pub battlefield: &'static [&'static str],
    /// The permanents that are tapped, tokens, face down or otherwise not plain cards.
    pub permanents: &'static [Permanent],
    /// Top first.
    pub graveyard: &'static [&'static str],
    pub exile: &'static [&'static str],
    /// The cards this player owns in the ante zone ([`crate::Scenario::ante`]).
    pub ante: &'static [&'static str],
    /// The cards available to bring in from outside the game.
    pub sideboard: &'static [&'static str],
    /// The card of `sideboard` this player revealed as their companion before the game
    /// began ([`crate::Scenario::companion`]).
    pub companion: Option<&'static str>,
    /// The Attraction deck, top first, and the sticker sheets ([`crate::Scenario::attractions`],
    /// [`crate::Scenario::sticker_sheets`]). None of these is a card of the deck.
    pub supplement: vellum_card::Supplement<'static>,
    /// What the player has just rolled to visit their Attractions ([`crate::Scenario::visits`]).
    pub visits: Option<u8>,
    /// Top first: the whole library, in order. A scenario that doesn't set it gets
    /// [`FILLER_LIBRARY`].
    pub library: &'static [&'static str],
    /// In a Commander game, the cards designated as this player's commanders (CR 903.3) that
    /// start outside the command zone, in another zone the setup names them in. Every card of
    /// `command` is a commander too.
    pub commanders: [Option<&'static str>; 2],
    /// The cards in this player's command zone at the start.
    pub command: &'static [&'static str],
    /// The color this player chose before the game began for the one of their commanders that asks
    /// for it (CR 903.4b), as Clara Oswald does.
    pub commander_color: vellum_card::Colors,
    /// The colors noted as this player drafted the cards that note colors
    /// ([`crate::Scenario::noted_draft_colors`]).
    pub draft_colors: vellum_card::Colors,
    /// What else this player noted as they drafted ([`crate::Scenario::noted_draft`]).
    pub draft_notes: vellum_card::DraftNotes,
    /// How many times this player has cast their one commander from the command zone before the
    /// scenario begins, which sets the commander tax (CR 903.8).
    pub commander_casts: u8,
    /// The combat damage this player has been dealt by each seat's commander before the
    /// scenario begins (CR 903.10a), indexed by the commander's owner's seat.
    pub commander_damage: [u8; Seat::MAX],
    /// How many times the Ring has tempted this player before the scenario begins, 0 to 4: the
    /// level of their emblem named The Ring (CR 701.54c).
    pub ring_level: u8,
    /// The permanent of theirs that is their Ring-bearer as the scenario begins (CR 701.54a),
    /// by card name.
    pub ring_bearer: Option<&'static str>,
}

impl PlayerSetup {
    /// This player's commanders: the cards of their command zone, then those `commanders`
    /// designates elsewhere. Two when a partner ability pairs them (CR 702.124a), and none
    /// outside a Commander game.
    pub fn commander_cards(&self) -> Vec<&'static str> {
        let elsewhere = self.commanders.into_iter().flatten();
        self.command
            .iter()
            .copied()
            .chain(elsewhere.filter(|card| !self.command.contains(card)))
            .collect()
    }

    /// Every permanent on this player's battlefield at the start, in order: the plain ones
    /// named in `battlefield`, then `permanents`.
    pub fn all_permanents(&self) -> impl Iterator<Item = Permanent> + '_ {
        self.battlefield
            .iter()
            .map(|&card| Permanent::new(card))
            .chain(self.permanents.iter().copied())
    }
}

impl PlayerSetup {
    /// A player at 20 life with no cards anywhere but [`FILLER_LIBRARY`], as
    /// [`crate::Scenario::new`] starts each one: `PlayerSetup { hand, ..PlayerSetup::NEW }`.
    pub const NEW: PlayerSetup = PlayerSetup {
        life: 20,
        speed: 0,
        counters: &[],
        hand: &[],
        battlefield: &[],
        permanents: &[],
        graveyard: &[],
        exile: &[],
        ante: &[],
        sideboard: &[],
        companion: None,
        supplement: vellum_card::Supplement::NONE,
        visits: None,
        library: FILLER_LIBRARY,
        commanders: [None; 2],
        command: &[],
        commander_color: vellum_card::Colors::NONE,
        draft_colors: vellum_card::Colors::NONE,
        draft_notes: vellum_card::DraftNotes::NONE,
        commander_casts: 0,
        commander_damage: [0; Seat::MAX],
        ring_level: 0,
        ring_bearer: None,
    };
}

impl Scenario {
    /// Starts as `player` has rolled `result` to visit their Attractions (see CR 701.52a): each of
    /// theirs with that number lit up has been visited, and its ability triggers.
    #[must_use]
    pub const fn visits(mut self, player: Seat, result: u8) -> Scenario {
        self.setup.players[self.seat(player)].visits = Some(result);
        self
    }

    /// Gives this player an Attraction deck of exactly these printings, the top card first.
    #[must_use]
    pub const fn attractions(
        mut self,
        player: Seat,
        prints: &'static [vellum_card::AttractionPrint],
    ) -> Scenario {
        self.setup.players[self.seat(player)].supplement.attractions = prints;
        self
    }

    /// Gives this player these sticker sheets, in this order. A sheet listed twice is two
    /// sheets, as two copies of an insert are in a limited pool.
    #[must_use]
    pub const fn sticker_sheets(
        mut self,
        player: Seat,
        sheets: &'static [vellum_card::SheetId],
    ) -> Scenario {
        self.setup.players[self.seat(player)].supplement.sheets = sheets;
        self
    }
}
