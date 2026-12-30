//! "Each player [may] search their library for [cards] and put them onto the battlefield. Then each
//! player who searched their library this way shuffles" ([`Effect::ForEachPlayer`] of an
//! [`Effect::Search`]): the players search in turn, and then every card enters at once.
//!
//! Implements: none. Asks and acts in the order the parent module declares (CR 101.4).

use vellum_card::{Effect, Found, Players, Zone};

use crate::actions::shuffle::shuffle;
use crate::bitboard::Bitboard;
use crate::card::Flow;
use crate::ids::Seat;
use crate::interpret::Run;
use crate::layout::Layout;
use crate::zones::{put_onto_battlefield_by, put_onto_battlefield_tapped};

/// Whether the cards that `effect`, done for each player, has that player find in their library
/// enter the battlefield tapped. `None` if it is no search that puts cards onto the battlefield.
pub(super) fn enters(effect: &Effect) -> Option<bool> {
    match effect {
        // "If they lost one, they may search", asked of each player in turn.
        Effect::If {
            then,
            otherwise: None,
            ..
        }
        | Effect::May {
            player: Players::ThatPlayer,
            effect: then,
        } => enters(then),
        Effect::Search {
            player: Players::ThatPlayer,
            found: Found::OntoBattlefieldTapped,
            ..
        } => Some(true),
        Effect::Search {
            player: Players::ThatPlayer,
            found: Found::OntoBattlefield,
            ..
        } => Some(false),
        _ => None,
    }
}

impl<L: Layout> Run<'_, '_, L> {
    /// Carries out `effect`, a search or the offer of one ([`enters`]), for each of `players`. Each
    /// in turn order is asked and searches, and what they find stays in their library. Then all the
    /// cards enter the battlefield as one event, and then each player who searched shuffles (see
    /// [CR 101.4]): "Then the actions happen simultaneously." So nobody has seen what an earlier
    /// player found, and a permanent that enters sees the others enter with it.
    ///
    /// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
    #[cold]
    #[inline(never)]
    pub(super) fn search_together(
        &mut self,
        players: Players,
        starting_with_you: bool,
        effect: &'static Effect,
        tapped: bool,
    ) -> Flow {
        let outer = self.registers.found_together.replace(Box::default());
        let done = self.each_player_in_turn(players, starting_with_you, effect);
        let searches = std::mem::replace(&mut self.registers.found_together, outer);
        done?;
        let searches = searches.map_or_else(Vec::new, |searches| *searches);
        let all = (searches.iter()).fold(Bitboard::EMPTY, |all, &(_, cards)| all | cards);
        let put = if tapped {
            put_onto_battlefield_tapped
        } else {
            put_onto_battlefield_by
        };
        let game = self.game();
        if game.state.shares_zones() {
            // A card of a shared library belongs to the player who takes it, and a batch of moves
            // has one taker.
            for &(player, cards) in &searches {
                put(game, player, cards)?;
            }
        } else if let Some(&(first, _)) = searches.first() {
            put(game, first, all)?;
        }
        for &(player, _) in &searches {
            shuffle(game, player)?;
        }
        self.registers.outcome = self.now_in(all, Zone::Battlefield);
        Ok(())
    }

    /// The cards that the searches of [`Run::search_together`] have found so far, or `None` outside
    /// one. In a game with one library for all players, no other player finds them again.
    pub(crate) fn held_finds(&self) -> Option<Bitboard<L::Slot>> {
        let held = self.registers.found_together.as_deref()?;
        Some((held.iter()).fold(Bitboard::EMPTY, |all, &(_, cards)| all | cards))
    }

    /// Leaves `cards`, which `player` just found, in the library until every player has searched, if
    /// this search is one of [`Run::search_together`]. Whether it is.
    pub(crate) fn hold_find(&mut self, player: Seat, cards: Bitboard<L::Slot>) -> bool {
        let Some(held) = self.registers.found_together.as_deref_mut() else {
            return false;
        };
        held.push((player, cards));
        true
    }
}
