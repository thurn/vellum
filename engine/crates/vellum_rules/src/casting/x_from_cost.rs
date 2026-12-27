//! An activated ability or spell whose X is settled by what its cost sacrifices or discards
//! ([`Ability::x_from_cost`]): "Sacrifice a creature you control with mana value X other than
//! Sidisi: Return target creature card with mana value X plus 1 from your graveyard to the
//! battlefield." Or "Discard a card with mana value X: Counter target spell with mana value X."
//!
//! Implements: none. Chooses and pays a cost part of the rules `casting` declares.
//!
//! The player announces X before the targets (see [CR 601.2b] and see [CR 602.2b]), and only a
//! object that can pay the cost gives it a value (see CR 107.3a). So the machine asks for that object
//! first ([`CastStep::Reduced`]): its characteristic is the X announced, the stack entry keeps
//! it, and it is sacrificed or discarded as the cost is paid, once the targets are chosen. An object is
//! offered only if the ability has a legal target with that X, so that the activation can be
//! completed.
//!
//! A spell's part is in its additional cost (Nahiri's Sacrifice), and its mana is paid before
//! the permanent is sacrificed. So the mana payment must leave the permanent chosen
//! ([`spell_part_payable`]), and one that would have to make that mana is not offered.
//!
//! [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
//! [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b

use crate::bitboard::Bitboard;
use crate::card::Face;
use crate::card::{Ability, AbilityKind, Chosen, CostAction, CostPart, Prompt, Purpose, Words};
use crate::continuous::rule_change::cant_sacrifice_to_pay;
use crate::decision::{Candidates, Decision, DecisionKind, Opt};
use crate::engine::collapse;
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::replacement::event::Sink;
use crate::state::{Casting, StackEntry, StackItem, State, Zone, ZoneKey};
use crate::table::GameTable;

use super::costs::{Payability, total_cost};
use super::legal::Failure;
use super::parts;
use super::steps::top;
use super::targets::{Itself, targetable_through};

/// Whether `entry` is such an ability or spell. Read only in a game that has one
/// ([`Capability::XTargets`](crate::table::Capability::XTargets)).
#[cold]
#[inline(never)]
pub(super) fn of_entry<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> bool {
    matches!(
        entry.item,
        StackItem::Activated { .. } | StackItem::Spell { .. }
    ) && entry.ability_in(t).is_some_and(Ability::takes_x_from_cost)
}

/// The part of the cost of `ability` that settles its X, if one does.
pub(super) fn part(ability: &Ability) -> Option<(CostAction, &'static Chosen)> {
    ability
        .takes_x_from_cost()
        .then(|| first_chosen(ability.cost().parts()))
        .flatten()
}

fn first_chosen(parts: &'static [CostPart]) -> Option<(CostAction, &'static Chosen)> {
    parts.iter().find_map(|part| {
        if let CostPart::Chosen(action, chosen) = part {
            Some((*action, chosen))
        } else {
            None
        }
    })
}

/// The spell ability of `face` whose X its additional cost settles, with that cost's part.
fn of_face(face: &Face) -> Option<(&'static Ability, &'static Chosen)> {
    let ability = (face.abilities.iter()).find(|a| a.takes_x_from_cost())?;
    (ability.kind() == AbilityKind::Spell)
        .then(|| first_chosen(face.additional_cost))
        .flatten()
        .map(|(_, chosen)| (ability, chosen))
}

/// The part of the cost of `entry` that settles its X, if one does.
pub(super) fn part_of<L: Layout>(
    t: &GameTable,
    entry: &StackEntry<L>,
) -> Option<(CostAction, &'static Chosen)> {
    of_stack(t, entry).map(|(_, action, chosen)| (action, chosen))
}

/// Whether the additional cost of casting `face` has a part that settles the spell's X.
pub(super) fn settles(face: &Face) -> bool {
    of_face(face).is_some()
}

/// The ability of `entry` whose X its cost settles, and the part that settles it.
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
fn of_stack<L: Layout>(
    t: &GameTable,
    entry: &StackEntry<L>,
) -> Option<(&'static Ability, CostAction, &'static Chosen)> {
    if let StackItem::Spell { card, face, .. } = entry.item {
        // A spell's part is a sacrifice.
        return of_face(t.def(card).face(face))
            .map(|(ability, chosen)| (ability, CostAction::Sacrifice, chosen));
    }
    let ability = entry.ability_in(t)?;
    part(ability).map(|(action, chosen)| (ability, action, chosen))
}

/// The permanent chosen for the spell of the card in `slot` on top of the stack, whose
/// sacrifice settles its X. No mana ability may move it, though it may still be tapped for mana.
pub(crate) fn spell_paid<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Option<L::Slot> {
    let entry = s.stack().last()?;
    let StackItem::Spell {
        paid: Some(paid), ..
    } = entry.item
    else {
        return None;
    };
    (entry.spell()?.slot == slot && of_stack(t, entry).is_some()).then_some(paid.slot)
}

/// Whether `player` has a permanent to pay the part of casting `face` of the card in `slot`
/// that settles its X, and, once one is chosen for the spell on the stack, still has that one:
/// the mana payment may not use it up.
#[cold]
#[inline(never)]
pub(super) fn spell_part_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> bool {
    let Some((ability, chosen)) = of_face(face) else {
        return false;
    };
    let cast = s.stack().last().filter(|entry| {
        entry.spell().is_some_and(|spell| spell.slot == slot) && of_stack(t, entry).is_some()
    });
    if let Some(StackItem::Spell {
        paid: Some(paid), ..
    }) = cast.map(|entry| entry.item)
    {
        return s.current(paid).is_some();
    }
    let words = s.words_of(slot);
    let part = (ability, CostAction::Sacrifice, chosen);
    !choices(s, t, player, slot, part, words, false).is_empty()
}

/// The X that the object in `slot` gives the part `chosen`: its characteristic that the part
/// compares with X. None for a negative number, which no X is.
fn x_of<L: Layout>(s: &State<L>, t: &GameTable, chosen: &Chosen, slot: L::Slot) -> Option<u64> {
    let stat = chosen.filter.equal_to_x()?;
    u64::try_from(s.filter_stat(t, slot, stat)).ok()
}

/// The permanents `player` may sacrifice, or the cards in their hand they may discard, for the cost of `ability` of the object in `itself`:
/// those the part accepts with the X each gives it, and, if `aimed`, with which the ability has a
/// legal target. One that can't be sacrificed for a cost is not among them (see CR 118.3).
fn choices<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    (ability, action, chosen): (&Ability, CostAction, &Chosen),
    words: Words,
    aimed: bool,
) -> Bitboard<L::Slot> {
    let discards = action == CostAction::Discard;
    let from = if discards {
        s.only_cards(s.zone(ZoneKey::Of(player, Zone::Hand)))
    } else {
        s.battlefield().iter().copied().collect()
    };
    from.filter(|slot| {
            !(chosen.other && slot == itself)
                && (discards
                    || s.controller(slot) == player && !cant_sacrifice_to_pay(s, t, player, slot))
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
    let none = |aimed| {
        part(ability).is_none_or(|(action, chosen)| {
            let part = (ability, action, chosen);
            choices(s, t, player, slot, part, words, aimed).is_empty()
        })
    };
    if none(false) {
        Some(Failure::Cost)
    } else if aimed && none(true) {
        Some(Failure::Target)
    } else {
        None
    }
}

/// The question that settles X: which permanent to sacrifice or card to discard. A spell leaves out a permanent
/// without which its mana can't be paid.
pub(super) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<Decision<L>, Full> {
    let entry = top(s);
    let spell = entry.spell();
    let source = spell.map(|spell| spell.slot);
    let source = source.or_else(|| entry.source().map(|source| source.slot));
    let part = of_stack(t, entry);
    let purpose = match part {
        Some((_, CostAction::Discard, _)) => Purpose::Discard,
        _ => Purpose::Sacrifice,
    };
    let mut able = match (part, source) {
        (Some(part), Some(source)) => {
            let ability = part.0;
            let words = s.entry_words(entry);
            let aimed = ability.modes().is_none();
            choices(s, t, c.player, source, part, words, aimed)
        }
        _ => Bitboard::EMPTY,
    };
    if spell.is_some() {
        let cost = total_cost(s, t, entry, c)?;
        for slot in able.sorted(|slot| slot) {
            let mut after = s.clone();
            after.record_paid_object(s.object_ref(slot));
            let entry = top(&after);
            if !Payability::of(&after, t, entry).covers(&after, t, c, entry, cost)? {
                able.remove(slot);
            }
        }
    }
    Ok(Decision {
        player: c.player,
        decider: c.player,
        kind: DecisionKind::ChooseObject,
        candidates: Candidates::Objects(collapse(s, able)),
        prompt: Prompt::new(purpose).most(1),
        about: Bitboard::EMPTY,
        filter: None,
    })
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
        unreachable!("an object to pay the cost with");
    };
    let slot = crate::zones::tokens::stack::split_one(s, sink, slot)?;
    let (_, _, chosen) = of_stack(t, top(s)).expect("a cost that settles X");
    let x = x_of(s, t, chosen, slot).expect("an object offered gives an X");
    s.announce_x(L::Count::try_from_u64(x).ok_or(Full::here())?);
    s.record_paid_object(s.object_ref(slot));
    Ok(())
}

/// Sacrifices or discards the object chosen for the ability or spell on top of the stack, as its
/// cost is paid. It is still there: an ability's cost has no mana, and a spell's mana payment leaves it
/// ([`spell_part_payable`]).
#[cold]
#[inline(never)]
pub(super) fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    action: CostAction,
    chosen: &Chosen,
) -> Result<(), Full> {
    let entry = top(s);
    let (StackItem::Activated {
        paid: Some(paid), ..
    }
    | StackItem::Spell {
        paid: Some(paid), ..
    }) = entry.item
    else {
        unreachable!("the permanent chosen as X was announced");
    };
    let player = entry.controller();
    let objects = Bitboard::single(paid.slot);
    // Which part it is matters only for a spell.
    if parts::keeps_paid(t, entry, action, None) {
        parts::record_paid(s, t, sink, action, objects)?;
    }
    parts::pay_with_all(s, t, sink, action, chosen, player, objects)
}
