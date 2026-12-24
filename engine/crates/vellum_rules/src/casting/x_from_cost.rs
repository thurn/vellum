//! An activated ability whose X is settled by what its cost sacrifices
//! ([`Ability::x_from_cost`]): "Sacrifice a creature you control with mana value X other than
//! Sidisi: Return target creature card with mana value X plus 1 from your graveyard to the
//! battlefield."
//!
//! Implements: none. Chooses and pays a cost part of the rules `casting` declares.
//!
//! The player announces X before the targets (see [CR 601.2b] and see [CR 602.2b]), and only a
//! permanent that can be sacrificed gives it a value. So the machine asks for that permanent
//! first ([`CastStep::Reduced`]): its characteristic is the X announced, the stack entry keeps
//! it, and it is sacrificed as the cost is paid, once the targets are chosen. A permanent is
//! offered only if the ability has a legal target with that X, so that the activation can be
//! completed.
//!
//! [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
//! [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b

use crate::bitboard::Bitboard;
use crate::card::{Ability, Chosen, CostAction, CostPart, Prompt, Purpose, Words};
use crate::decision::{Candidates, Decision, DecisionKind, Opt};
use crate::engine::collapse;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::replacement::event::Sink;
use crate::state::{Casting, StackEntry, StackItem, State};
use crate::table::GameTable;

use super::legal::Failure;
use super::parts;
use super::steps::top;
use super::targets::{Itself, targetable_through};

/// Whether `entry` is such an ability. Read only in a game that has one
/// ([`Capability::XTargets`](crate::table::Capability::XTargets)).
#[cold]
#[inline(never)]
pub(super) fn of_entry<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> bool {
    matches!(entry.item, StackItem::Activated { .. })
        && entry.ability_in(t).is_some_and(Ability::takes_x_from_cost)
}

/// The part of the cost of `ability` that settles its X, if one does.
pub(super) fn part(ability: &Ability) -> Option<(CostAction, &'static Chosen)> {
    if !ability.takes_x_from_cost() {
        return None;
    }
    (ability.cost().parts().iter()).find_map(|part| {
        if let CostPart::Chosen(action, chosen) = part {
            Some((*action, chosen))
        } else {
            None
        }
    })
}

/// The X that the object in `slot` gives the part `chosen`: its characteristic that the part
/// compares with X. None for a negative number, which no X is.
fn x_of<L: Layout>(s: &State<L>, t: &GameTable, chosen: &Chosen, slot: L::Slot) -> Option<u64> {
    let stat = chosen.filter.equal_to_x()?;
    u64::try_from(s.filter_stat(t, slot, stat)).ok()
}

/// The permanents `player` may sacrifice for the cost of `ability` of the object in `itself`:
/// those the part accepts with the X each gives it, and, if `aimed`, with which the ability has a
/// legal target.
fn choices<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    ability: &Ability,
    words: Words,
    aimed: bool,
) -> Bitboard<L::Slot> {
    let Some((_, chosen)) = part(ability) else {
        return Bitboard::EMPTY;
    };
    s.battlefield()
        .iter()
        .copied()
        .filter(|&slot| {
            !(chosen.other && slot == itself)
                && s.controller(slot) == player
                && x_of(s, t, chosen, slot).is_some_and(|x| {
                    (chosen.filter).matches_wide(s, t, slot, player, &words, x)
                        && (!aimed || {
                            let source = Some(s.object_ref(itself));
                            let ability = Some(ability);
                            let whose = Itself::default();
                            targetable_through(s, t, ability, player, whose, x, source, || words)
                        })
                })
        })
        .collect()
}

/// Why `player` can't pay the part that settles X, if they can't: they control no such permanent,
/// or, if `aimed`, none whose X gives the ability a legal target.
#[cold]
#[inline(never)]
pub(super) fn failure<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &Ability,
    words: Words,
    aimed: bool,
) -> Option<Failure> {
    let none = |aimed| choices(s, t, player, slot, ability, words, aimed).is_empty();
    if none(false) {
        Some(Failure::Cost)
    } else if aimed && none(true) {
        Some(Failure::Target)
    } else {
        None
    }
}

/// The question that settles X: which permanent to sacrifice.
pub(super) fn decision<L: Layout>(s: &State<L>, t: &GameTable, c: &Casting<L>) -> Decision<L> {
    let entry = top(s);
    let able = match (entry.ability_in(t), entry.source()) {
        (Some(ability), Some(source)) => {
            let words = s.entry_words(entry);
            let aimed = ability.modes().is_none();
            choices(s, t, c.player, source.slot, ability, words, aimed)
        }
        _ => Bitboard::EMPTY,
    };
    Decision {
        player: c.player,
        decider: c.player,
        kind: DecisionKind::ChooseObject,
        candidates: Candidates::Objects(collapse(s, able)),
        prompt: Prompt::new(Purpose::Sacrifice).most(1),
        about: Bitboard::EMPTY,
        filter: None,
    }
}

/// Announces the X that the permanent answered gives the ability, and keeps the permanent on the
/// ability's stack entry. Nothing is sacrificed yet.
pub(super) fn choose<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    option: Option<Opt<L>>,
    object: Option<L::Slot>,
) -> Result<(), Full> {
    let ((Some(Opt::Object(slot)), _) | (_, Some(slot))) = (option, object) else {
        unreachable!("a permanent to sacrifice");
    };
    let slot = crate::zones::tokens::stack::split_one(s, sink, slot)?;
    let (_, chosen) = (top(s).ability_in(t))
        .and_then(part)
        .expect("an ability whose cost settles X");
    let x = x_of(s, t, chosen, slot).expect("a permanent offered gives an X");
    s.announce_x(L::Count::try_from_u64(x).ok_or(Full::here())?);
    s.record_paid_object(s.object_ref(slot));
    Ok(())
}

/// Sacrifices the permanent chosen for the ability on top of the stack, as its cost is paid. It is
/// still there: nothing between the choice and the payment moves a permanent, since the cost has
/// no mana.
#[cold]
#[inline(never)]
pub(super) fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    chosen: &Chosen,
) -> Result<(), Full> {
    let entry = top(s);
    let StackItem::Activated {
        paid: Some(paid), ..
    } = entry.item
    else {
        unreachable!("the permanent chosen as X was announced");
    };
    let player = entry.controller();
    let objects = Bitboard::single(paid.slot);
    let action = CostAction::Sacrifice;
    // Which part it is matters only for a spell.
    if parts::keeps_paid(t, entry, action, None) {
        parts::record_paid(s, t, sink, action, objects)?;
    }
    parts::pay_with_all(s, t, sink, action, chosen, player, objects)
}
