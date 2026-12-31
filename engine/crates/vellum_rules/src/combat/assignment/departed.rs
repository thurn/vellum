//! Divisions of combat damage that are open as a player leaves the game: what was divided
//! among creatures that are all still there stands, and the rest is asked again (see
//! [CR 800.4a]).
//!
//! Implements: none. The combat damage module declares the rules of assigning damage.
//!
//! [CR 800.4a]: https://yawgatog.com/resources/magic-rules/#R8004a

use vellum_kernel::UnsignedNumber as _;

use super::{assign, assigned, assigns_now, deal, exact_damage, freely};
use super::{lethal_damage, lethal_targets, next_division, recipients};
use crate::bitboard::Bitboard;
use crate::card::Keywords;
use crate::combat::has;
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::state::{DamageShare, LethalAssignment, Pending, State};
use crate::table::GameTable;

/// Goes on with [`Pending::CombatDamage`].
pub(crate) fn settle_damage<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    done: Bitboard<L::Slot>,
    lethal: &[LethalAssignment<L>],
) -> Result<(), Full> {
    let stands = |source: L::Slot| {
        if !assigns_now(s, source) {
            return false;
        }
        let picks = lethal_targets(source, lethal);
        // An attacker assigning as though it weren't blocked is picked for itself.
        if picks.contains(source) {
            return true;
        }
        let deathtouch = has(s, source, Keywords::DEATHTOUCH);
        (picks & !recipients(s, source)).is_empty()
            && (picks.one_per_stack()).sum(|slot| lethal_damage(s, t, slot, deathtouch).to_u64())
                <= assigned(s, t, source).to_u64()
    };
    let mut kept: L::Queue<LethalAssignment<L>, 32> = Default::default();
    for &pick in lethal {
        if stands(pick.source) {
            kept.push(pick)?;
        }
    }
    let done = done.filter(stands);
    if let Some(source) = next_division(s, t, done) {
        s.ask(Pending::CombatDamage {
            source,
            done,
            lethal: kept,
        });
        return Ok(());
    }
    s.settle_question();
    deal(s, t, sink, assign(s, t, kept.as_slice())?.as_slice())
}

/// Goes on with [`Pending::ExactCombatDamage`]. The source being divided starts over.
pub(crate) fn settle_exact<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    done: Bitboard<L::Slot>,
    shares: &[DamageShare<L>],
) -> Result<(), Full> {
    let done = done.filter(|source| {
        if !assigns_now(s, source) {
            return false;
        }
        let among = freely::among(s, shares, source);
        let mut given = 0;
        for share in shares.iter().filter(|share| share.source == source) {
            // An attacker assigning as though it weren't blocked names itself.
            if (share.target).is_some_and(|to| to != source && !among.contains(to)) {
                return false;
            }
            given += share.amount.to_u64();
        }
        given == assigned(s, t, source).to_u64()
    });
    let mut kept: L::Queue<DamageShare<L>, 32> = Default::default();
    // A creature whose damage is divided freely stays so while it assigns any.
    let stays = |share: &DamageShare<L>| {
        done.contains(share.source)
            || freely::is_mark(share)
                && assigns_now(s, share.source)
                && s.defending_player(share.source).is_some()
    };
    for &share in shares.iter().filter(|&share| stays(share)) {
        kept.push(share)?;
    }
    exact_damage::advance(s, t, sink, done, kept)
}
