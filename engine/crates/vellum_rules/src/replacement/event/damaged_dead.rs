//! The cards of the creatures that died this turn after an object had dealt damage to them, for "if a
//! creature dealt damage by this creature this turn died, put that card onto the battlefield"
//! ([`vellum_card::Objects::DiedThisTurnDamagedByThis`]).
//!
//! Implements: none. The kernel keeps what the rules note here.

use vellum_card::Types;
use vellum_kernel::memos::Link;

use super::PreparedMove;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{Memo, State, Zone};
use crate::table::GameTable;

/// A card that dies, with one of the objects that dealt the creature damage this turn.
pub(super) type DamagedDead<L> = (<L as Layout>::Slot, Link<L>);

/// The cards of the creatures among `moves` that die (see CR 700.4), with what dealt damage to each
/// this turn, read before any moves: a permanent forgets it as it leaves. The creature's types are those
/// it has just before it dies (see CR 603.10a). Each card of a merged creature is one (see CR 731.3), and
/// a token is no card.
#[cold]
#[inline(never)]
pub(super) fn before<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    moves: &[PreparedMove<L>],
) -> Vec<DamagedDead<L>> {
    let mut found = Vec::new();
    for &(slot, from, dest, _, _) in moves {
        if (from, dest) != (Zone::Battlefield, Zone::Graveyard)
            || !s.types(t, slot).intersects(Types::CREATURE)
        {
            continue;
        }
        for source in s.links_to_damagers(slot) {
            for card in std::iter::once(slot).chain(s.pile(slot)) {
                if !s.object(card).is_token() && !L::TOKEN_POOL.contains(card) {
                    found.push((card, source));
                }
            }
        }
    }
    found
}

/// Has each card of `dead` that is in a graveyard now remember what had dealt damage to the creature it
/// was. One that its owner put into the command zone instead (see CR 903.9) is not.
pub(super) fn note<L: Layout>(s: &mut State<L>, dead: &[DamagedDead<L>]) -> Result<(), Full> {
    for &(card, source) in dead {
        if s.object(card).zone() == Zone::Graveyard {
            s.remember(card, Memo::DiedDamagedBy(source))?;
        }
    }
    Ok(())
}
