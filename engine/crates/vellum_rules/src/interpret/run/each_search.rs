//! "Each player [may] search their library for [cards] and put them onto the battlefield. Then each
//! player who searched their library this way shuffles" ([`Effect::ForEachPlayer`] of an
//! [`Effect::Search`]): the players search in turn, and then every card enters at once.
//!
//! Implements: none. Asks and acts in the order the parent module declares (CR 101.4).

use vellum_card::{Effect, Found, Players, Prompt, Purpose, Zone};
use vellum_kernel::event::OwnEntry;
use vellum_kernel::memos::Inherited;

use crate::actions::shuffle::shuffle;
use crate::bitboard::Bitboard;
use crate::card::{Flow, Stop};
use crate::ids::Seat;
use crate::interpret::{Run, choices};
use crate::layout::Layout;
use crate::replacement::event::Entry;
use crate::zones::{put_onto_battlefield_by, put_onto_battlefield_tapped};

/// How the cards that the searches of [`Run::search_together`] found enter the battlefield.
#[derive(Clone, Copy)]
pub(super) struct Enters {
    pub tapped: bool,
    /// One of each player's cards enters under the control of the ability's controller.
    pub one_under_you: bool,
}

/// How the cards that `effect`, done for each player, has that player find in their library
/// enter the battlefield. `None` if it is no search that puts cards onto the battlefield.
pub(super) fn enters(effect: &Effect) -> Option<Enters> {
    // "If they lost one, they may search", asked of each player in turn.
    if let Effect::If {
        then,
        otherwise: None,
        ..
    }
    | Effect::May {
        player: Players::ThatPlayer,
        effect: then,
    } = effect
    {
        return enters(then);
    }
    let Effect::Search {
        player: Players::ThatPlayer,
        found,
        ..
    } = *effect
    else {
        return None;
    };
    let one_under_you = found == Found::OntoBattlefieldTappedOneUnderYou;
    let tapped = one_under_you || found == Found::OntoBattlefieldTapped;
    (tapped || found == Found::OntoBattlefield).then_some(Enters {
        tapped,
        one_under_you,
    })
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
        enters: Enters,
    ) -> Flow {
        let outer = self.registers.found_together.replace(Box::default());
        let done = self.each_player_in_turn(players, starting_with_you, effect);
        let searches = std::mem::replace(&mut self.registers.found_together, outer);
        done?;
        let searches = searches.map_or_else(Vec::new, |searches| *searches);
        let all = (searches.iter()).fold(Bitboard::EMPTY, |all, &(_, cards)| all | cards);
        let own = if enters.one_under_you {
            self.name_one_each(&searches)?
        } else {
            Vec::new()
        };
        let put = if enters.tapped {
            put_onto_battlefield_tapped
        } else {
            put_onto_battlefield_by
        };
        let game = self.game();
        game.sink.kinds = own;
        let put = if game.state.shares_zones() {
            // A card of a shared library belongs to the player who takes it, and a batch of moves
            // has one taker.
            (searches.iter()).try_for_each(|&(player, cards)| put(game, player, cards))
        } else {
            (searches.first()).map_or(Ok(()), |&(first, _)| put(game, first, all))
        };
        game.sink.kinds.clear();
        put?;
        for &(player, _) in &searches {
            shuffle(game, player)?;
        }
        self.registers.outcome = self.now_in(all, Zone::Battlefield);
        Ok(())
    }

    /// "They each put one of those cards onto the battlefield tapped under your control": each
    /// player of `searches` who found any names one, in the order they searched. The others
    /// enter as the batch does, under their owners' control.
    fn name_one_each(
        &mut self,
        searches: &[(Seat, Bitboard<L::Slot>)],
    ) -> Result<Vec<OwnEntry<L>>, Stop> {
        let you = self.you();
        let mut named = Vec::with_capacity(searches.len());
        for &(player, cards) in searches {
            if cards.is_empty() {
                continue;
            }
            let (game, resolution) = self.resolving();
            let prompt = Prompt::new(Purpose::Choose).most(1);
            let card = choices::pick(game, resolution, player, cards, prompt)?;
            named.push(OwnEntry {
                token: card,
                face: Entry::<L>::default().face,
                inherited: Inherited::x(Entry::<L>::default().x),
                attach: None,
                controller: Some(you),
            });
        }
        Ok(named)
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
