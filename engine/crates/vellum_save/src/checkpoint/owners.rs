//! The cards of a game played for ante that have changed owner, as a checkpoint records them.
//! "The owner of a card in the game is the player who started the game with it in their deck"
//! ([CR 108.3](https://yawgatog.com/resources/magic-rules/#R1083)) until a card of ante says
//! otherwise ([CR 407.3](https://yawgatog.com/resources/magic-rules/#R4073)): "These are the
//! only cards that can add or remove cards from the ante zone or change a card's owner."
//!
//! A new game deals each player their own deck, so a rebuild takes such a card from the deck of
//! its first owner and gives it to its owner.

use serde::{Deserialize, Serialize};
use vellum_engine::ids::SlotId;
use vellum_engine::{GameTable, Layout, Seat, State, Zone};

use super::library::take_out;
use super::{Side, name};
use crate::save::ZoneName;

/// A card off the battlefield that its owner did not first own.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Gained {
    pub card: String,
    /// The zone it is in, of its owner's.
    pub zone: ZoneName,
    /// The seat that first owned it.
    pub first: u8,
}

/// The zones whose cards of another first owner [`gained`] lists.
const LISTED: [Zone; 5] = [
    Zone::Hand,
    Zone::Graveyard,
    Zone::Exile,
    Zone::Library,
    Zone::Ante,
];

/// The slots of the cards with an owner other than their first, and those two players.
fn changed<L: Layout>(t: &GameTable, s: &State<L>) -> impl Iterator<Item = (L::Slot, Seat, Seat)> {
    let slots = (State::<L>::KEEPS_ANTE && t.for_ante()).then(L::Slot::all);
    slots.into_iter().flatten().filter_map(|slot| {
        let o = s.object(slot);
        let owner = o.owner().filter(|_| o.zone() != Zone::Nowhere)?;
        let first = s.first_owner(slot).filter(|&first| first != owner)?;
        Some((slot, owner, first))
    })
}

/// The cards `p` owns off the battlefield that another player first owned, in order.
pub(super) fn gained<L: Layout>(t: &GameTable, s: &State<L>, p: Seat) -> Vec<Gained> {
    let mut cards: Vec<Gained> = changed(t, s)
        .filter(|&(slot, owner, _)| owner == p && LISTED.contains(&s.object(slot).zone()))
        .map(|(slot, _, first)| Gained {
            card: name(t, s, slot),
            zone: s.object(slot).zone().into(),
            first: first.get(),
        })
        .collect();
    cards.sort();
    cards
}

/// What a board would lose of a card with another first owner, in a zone it does not list.
pub(super) fn unlisted<L: Layout>(t: &GameTable, s: &State<L>) -> Option<String> {
    changed(t, s)
        .map(|(slot, ..)| (slot, s.object(slot).zone()))
        .find(|(_, zone)| *zone != Zone::Battlefield && !LISTED.contains(zone))
        .map(|(slot, zone)| format!("{} with a new owner in {zone:?}", name(t, s, slot)))
}

/// The cards of the ante zone that `p` owns, in name order.
pub(super) fn ante<L: Layout>(t: &GameTable, s: &State<L>, p: Seat) -> Vec<String> {
    s.ante_zone()
        .filter(|slot| s.object(slot).owner() == Some(p))
        .sorted(|slot| name(t, s, slot))
}

/// A card named `card` that `first` owns in their library, made `owner`'s, on top of `owner`'s
/// library.
pub(super) fn take_gained<L: Layout>(
    t: &GameTable,
    s: &mut State<L>,
    owner: Seat,
    first: Seat,
    card: &str,
) -> Result<L::Slot, String> {
    let slot = (s.library(first).iter().copied())
        .find(|&slot| s.definition_name(t, slot) == card && s.first_owner(slot) == Some(first))
        .ok_or_else(|| format!("player {}'s deck has no {card} left", first.get()))?;
    s.set_card_owner(slot, owner)
        .map_err(|_| "a zone is full".to_owned())?;
    Ok(slot)
}

/// The cards of one side's [`Side::gained`] a rebuild has yet to take.
pub(super) struct Owned<'a>(Vec<&'a Gained>);

impl<'a> Owned<'a> {
    pub(super) fn new(side: &'a Side) -> Owned<'a> {
        Owned(side.gained.iter().collect())
    }

    /// A card named `card` for `p`'s `zone`, out of the library it was dealt into: one of the
    /// cards `p` gained there, while any is left, and else one of `p`'s own. Which of two
    /// cards of one name is which makes no difference to the rules.
    pub(super) fn take<L: Layout>(
        &mut self,
        t: &GameTable,
        s: &mut State<L>,
        p: Seat,
        zone: ZoneName,
        card: &str,
    ) -> Result<L::Slot, String> {
        match self.0.iter().position(|g| g.zone == zone && g.card == card) {
            Some(at) => {
                let first = seat(self.0.swap_remove(at).first)?;
                take_gained(t, s, p, first, card)
            }
            None => take_out(t, s, p, card),
        }
    }

    /// Puts the cards `p` gained that are in their library there. Fails where a card of
    /// another zone was not listed in that zone.
    pub(super) fn finish<L: Layout>(
        self,
        t: &GameTable,
        s: &mut State<L>,
        p: Seat,
    ) -> Result<(), String> {
        for g in self.0 {
            if g.zone != ZoneName::Library {
                return Err(format!("player {} has no {} there", p.get(), g.card));
            }
            take_gained(t, s, p, seat(g.first)?, &g.card)?;
        }
        Ok(())
    }
}

fn seat(p: u8) -> Result<Seat, String> {
    Seat::try_new(p).ok_or_else(|| format!("no seat {p}"))
}
