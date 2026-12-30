//! Permanents that note the mana value of each card put into exile
//! ([`vellum_card::Amount::GreatestExiledThisTurn`]), as Bell Borca, Spectral Sergeant does.
//!
//! Implements: none. Notes what a batch of moves exiles, for the layers to read.

use super::PreparedMove;
use crate::fixed::Full;
use crate::layout::{Layout, Number as _};
use crate::state::{ObjectRef, State, Zone};
use crate::table::GameTable;

/// The cards of a batch that go to exile, and the permanents that will note them.
pub(super) struct Exiling<L: Layout> {
    noters: Vec<ObjectRef<L>>,
    cards: Vec<L::Slot>,
}

/// What the batch exiles and which permanents note it, read before anything moves: a permanent
/// notes a card only while it is on the battlefield with the ability, and the cards merged or
/// melded into a permanent go to exile with it, each a card of its own (see [CR 731.3]): "one
/// permanent leaves the battlefield and each of the individual components are put into the
/// appropriate zone." A token is no card (see CR 111.6). `None` where nothing is to be noted, as
/// for cards exiled `face_down`, which have no characteristics there (see CR 406.3).
///
/// [CR 731.3]: https://yawgatog.com/resources/magic-rules/#R7313
#[cold]
#[inline(never)]
pub(super) fn before<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    moves: &[PreparedMove<L>],
    face_down: bool,
) -> Option<Box<Exiling<L>>> {
    if face_down {
        return None;
    }
    let mut cards = Vec::new();
    for &(slot, from, dest, _, _) in moves {
        if from == Zone::Exile || dest != Zone::Exile {
            continue;
        }
        let under = (from == Zone::Battlefield).then(|| s.pile(slot));
        cards.extend(
            std::iter::once(slot)
                .chain(under.into_iter().flatten())
                .filter(|&card| !s.object(card).is_token() && !L::TOKEN_POOL.contains(card)),
        );
    }
    if cards.is_empty() {
        return None;
    }
    let noters: Vec<_> = (s.battlefield().iter())
        .filter(|&&slot| (s.abilities(t, slot)).any(|(_, ability)| ability.notes_exiled()))
        .map(|&slot| s.object_ref(slot))
        .collect();
    (!noters.is_empty()).then(|| Box::new(Exiling { noters, cards }))
}

/// Has each permanent still there note the mana value that each card has in exile, not the one it
/// had where it was before: {X} is 0 there (see CR 202.3e), and a double-faced card has its front
/// face up.
#[cold]
#[inline(never)]
pub(super) fn note<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    exiling: &Exiling<L>,
) -> Result<(), Full> {
    let greatest = (exiling.cards.iter())
        .filter(|&&card| s.object(card).zone() == Zone::Exile)
        .map(|&card| s.mana_value(t, card))
        .max();
    let value = L::Count::try_from_u64(greatest.unwrap_or(0)).ok_or(Full::here())?;
    for &noter in &exiling.noters {
        if s.permanent(noter).is_some() {
            s.note_exiled_mana_value(noter, value)?;
        }
    }
    Ok(())
}
