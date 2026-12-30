//! Two blocking creatures that exchange what they block
//! ([`vellum_card::KeywordEffect::SwapWhatTheyBlock`]).
//!
//! Implements: none. Uses the combat module's rules of who may block what (see CR 509.1a, CR 509.1b).

use vellum_card::{Objects, Types};

use crate::bitboard::Bitboard;
use crate::combat;
use crate::continuous::{layers, rule_change};
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::state::{CombatRole, State};
use crate::table::GameTable;

/// [`vellum_card::KeywordEffect::SwapWhatTheyBlock`]: if each of the two creatures `objects` names
/// could block all that the other blocks, both are removed from combat, and each then blocks what the
/// other did ([`combat::undeclared::block_again`]). Otherwise nothing happens, and so it is if one of
/// the two targets has become illegal, which leaves one creature here (see [CR 608.2b]). The outcome
/// is the two creatures.
///
/// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let objects = run.scene().objects(objects);
    let order = run.in_game_order(objects)?;
    let &[one, other] = order.as_slice() else {
        return Ok(Outcome::NOTHING);
    };
    let game = run.game();
    let (s, t) = (&mut *game.state, game.table);
    if !s.object(one).is_blocking() || !s.object(other).is_blocking() {
        return Ok(Outcome::NOTHING);
    }
    let blocked = |s: &State<L>, slot| -> Bitboard<L::Slot> {
        s.object(slot).blocked_attackers().iter().collect()
    };
    let (by_one, by_other) = (blocked(s, one), blocked(s, other));
    if !could_block(s, t, one, by_other) || !could_block(s, t, other, by_one) {
        return Ok(Outcome::NOTHING);
    }
    let struck = |s: &State<L>, slot| {
        matches!(
            s.object(slot).combat(),
            CombatRole::Blocking {
                struck_first: true,
                ..
            }
        )
    };
    let again = [
        (one, by_other, struck(s, one)),
        (other, by_one, struck(s, other)),
    ];
    for slot in [one, other] {
        if let Some(blocker) = s.permanent_at(slot) {
            s.remove_from_combat(blocker);
        }
    }
    layers::refresh(s, t, game.sink)?;
    combat::undeclared::block_again(s, t, game.sink, again)?;
    Ok(Outcome::acted_on(
        run.state(),
        Bitboard::single(one) | Bitboard::single(other),
    ))
}

/// Whether the blocking creature in `blocker` could block all of `attackers`: it is a creature and no
/// battle, untapped unless it may block tapped, kept from blocking by nothing, and may block that many
/// creatures ([`could_block_each`]). Costs to block don't count, since they
/// are paid only as blockers are declared. Any creature could block none.
fn could_block<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    blocker: L::Slot,
    attackers: Bitboard<L::Slot>,
) -> bool {
    let types = s.derived(blocker).types;
    attackers.is_empty()
        || types.contains(Types::CREATURE)
            && !types.contains(Types::BATTLE)
            && !combat::tapped_bars_block(s, t, blocker)
            && !rule_change::cant_block(s, t, blocker)
            && could_block_each(s, t, blocker, attackers)
}

/// Whether `blocker` may block as many creatures as it takes to block all of `attackers`, and each of
/// those for its evasion. Blocking one creature of a band blocks the whole band (see CR 702.22h), so a
/// band takes one block, of any of its members.
fn could_block_each<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    blocker: L::Slot,
    attackers: Bitboard<L::Slot>,
) -> bool {
    let mut left = attackers;
    let mut blocks = 0_usize;
    while let Some(first) = left.min(|slot| slot) {
        let band = s.combat_band(first);
        let together =
            left.filter(|slot| slot == first || band.is_some() && s.combat_band(slot) == band);
        if !together.any(|attacker| combat::can_block(s, t, blocker, attacker)) {
            return false;
        }
        left &= !together;
        blocks += 1;
    }
    blocks <= rule_change::most_blocks(s, t, blocker)
}
