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
//! An activated ability that discards the card may have {X} in its mana cost too: "{X}, Discard a
//! card with mana value X". Its player is offered only the cards whose mana value they can pay for
//! as X, with the card itself kept from making that mana ([`to_discard`]).
//!
//! [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
//! [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b

use crate::bitboard::Bitboard;
use crate::card::Face;
use crate::card::{
    Ability, AbilityKind, Castings, Chosen, CostAction, CostPart, KeyedGrants, Prompt, Purpose,
    Words,
};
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

use super::activation_payment::ActivationPayment;
use super::costs::{Payability, activation_mana_at, total_cost};
use super::legal::{Failure, spent_by_cost};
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
        && of_stack(t, entry).is_some()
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

/// The spell ability of `face` whose X settles from a part of the cost of casting it with the
/// options `costs`, with that part: of its additional cost, or of the alternative cost it pays
/// rather than {X} (see CR 107.3c), as "You may exile a red card with mana value X from your hand
/// rather than pay this spell's mana cost." A spell cast for its mana cost has none of the
/// latter, and announces X.
fn of_face(
    face: &Face,
    costs: Castings,
    grants: &KeyedGrants,
) -> Option<(&'static Ability, CostAction, &'static Chosen)> {
    let ability = (face.abilities.iter()).find(|a| a.takes_x_from_cost())?;
    if ability.kind() != AbilityKind::Spell {
        return None;
    }
    first_chosen(face.additional_cost)
        .or_else(|| {
            // Another option's part, such as escape's, settles nothing.
            (costs.paid(face, grants))
                .filter_map(|option| first_chosen(option.parts()))
                .find(|(_, chosen)| chosen.filter.equal_to_x().is_some())
        })
        .map(|(action, chosen)| (ability, action, chosen))
}

/// The part of the cost of `entry` that settles its X, if one does.
pub(super) fn part_of<L: Layout>(
    t: &GameTable,
    entry: &StackEntry<L>,
) -> Option<(CostAction, &'static Chosen)> {
    of_stack(t, entry).map(|(_, action, chosen)| (action, chosen))
}

/// Whether a part of the cost of casting `face` with `costs` settles the spell's X.
pub(super) fn settles(face: &Face, costs: Castings, grants: &KeyedGrants) -> bool {
    of_face(face, costs, grants).is_some()
}

/// The ability of `entry` whose X its cost settles, and the part that settles it.
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
fn of_stack<L: Layout>(
    t: &GameTable,
    entry: &StackEntry<L>,
) -> Option<(&'static Ability, CostAction, &'static Chosen)> {
    if let StackItem::Spell { card, face, .. } = entry.item {
        return of_face(t.def(card).face(face), entry.costs(), t.keyed_grants());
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
    (face, costs): (&Face, Castings),
) -> bool {
    let Some((ability, action, chosen)) = of_face(face, costs, t.keyed_grants()) else {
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
    let words = s.words_as_spell(slot);
    let part = (ability, action, chosen);
    !choices(s, t, player, slot, part, words, false).is_empty()
}

/// The card in a hand or graveyard that was chosen to settle the X of the activation `entry` of
/// `ability`, while it is still to be discarded or exiled. No mana ability of the same payment may exile, discard or reveal
/// it (see [CR 118.3]): "A player can't pay a cost without having the necessary resources to pay it
/// fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(super) fn to_discard<L: Layout>(
    s: &State<L>,
    ability: &Ability,
    entry: &StackEntry<L>,
) -> Option<L::Slot> {
    let StackItem::Activated {
        paid: Some(paid), ..
    } = entry.item
    else {
        return None;
    };
    (ability.takes_x_from_cost()
        && s.current(paid).is_some()
        && matches!(s.object(paid.slot).zone(), Zone::Hand | Zone::Graveyard))
    .then_some(paid.slot)
}

/// Whether `player` can pay the mana of `ability` of the object in `slot`, one with {X} in its mana
/// cost, once they discard `card`, whose mana value is that X. What raises or lowers the cost is
/// counted, and the card makes none of the mana.
fn covers_with<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &Ability,
    words: Words,
    (card, x): (L::Slot, u64),
) -> Result<bool, Full> {
    let cost = activation_mana_at(s, t, player, slot, ability, x, 0)?;
    if cost.is_zero() {
        return Ok(true);
    }
    let mut spent = spent_by_cost(s, t, slot, ability);
    spent.insert(card);
    let cost = (cost.map_generic(L::Mana::from).try_map_symbols()).ok_or(Full::here())?;
    ActivationPayment::new(s.object_ref(slot), player, spent, ability, words)
        .with_x(x)
        .adding(super::added_part::Owed::of(s, t, player, slot, ability))
        .payable(s, t, cost)
}

/// The X that the object in `slot` gives the part `chosen`: its characteristic that the part
/// compares with X. None for a negative number, which no X is.
fn x_of<L: Layout>(s: &State<L>, t: &GameTable, chosen: &Chosen, slot: L::Slot) -> Option<u64> {
    let stat = chosen.filter.equal_to_x()?;
    u64::try_from(s.filter_stat(t, slot, stat)).ok()
}

/// The permanents `player` may sacrifice, the cards in their hand or graveyard they may discard or
/// exile, or the cards in exile they may choose, for the cost of `ability` of the object in `itself`:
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
    let cards = action != CostAction::Sacrifice;
    let from_hand = cards && chosen.zone == Zone::Hand;
    let from = if from_hand {
        s.only_cards(s.zone(ZoneKey::Of(player, Zone::Hand)))
    } else if cards && chosen.zone == Zone::Exile {
        s.only_cards(s.in_zone(Zone::Exile))
    } else if cards {
        s.only_cards(s.graveyard(player).iter().copied().collect())
    } else {
        s.battlefield().iter().copied().collect()
    };
    from.filter(|slot| {
        // The spell being cast is not in its caster's hand to be exiled or discarded.
        !((chosen.other || from_hand) && slot == itself)
            && (cards || s.controller(slot) == player && !cant_sacrifice_to_pay(s, t, player, slot))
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
    } else if ability.cost().mana.x > 0 {
        mana_failure(s, t, player, slot, ability, words, aimed)
    } else if aimed && none(true) {
        Some(Failure::Target)
    } else {
        None
    }
}

/// [`failure`] of an ability with {X} in its mana cost, whose player has a card to discard: whether
/// they can pay for the X of one, and, if `aimed`, the ability has a legal target with that X.
fn mana_failure<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &Ability,
    words: Words,
    aimed: bool,
) -> Option<Failure> {
    let (action, chosen) = part(ability)?;
    let part = (ability, action, chosen);
    let covered = |aimed| {
        choices(s, t, player, slot, part, words, aimed).any(|card| {
            x_of(s, t, chosen, card).is_some_and(|x| {
                // One too large to count is tried again in a larger layout.
                covers_with(s, t, player, slot, ability, words, (card, x)).unwrap_or(true)
            })
        })
    };
    if !covered(false) {
        Some(Failure::Mana)
    } else if aimed && !covered(true) {
        Some(Failure::Target)
    } else {
        None
    }
}

/// The question that settles X: which permanent to sacrifice or card to discard. A spell leaves out
/// a permanent without which its mana can't be paid, and an ability with {X} in its mana cost a card
/// whose mana value can't be paid for.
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
        Some((_, CostAction::Exile, _)) => Purpose::ExileCost,
        Some((_, CostAction::Choose, _)) => Purpose::Choose,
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
        for slot in able.one_per_stack().sorted(|slot| slot) {
            let mut after = s.clone();
            after.record_paid_object(s.object_ref(slot));
            let entry = top(&after);
            if !Payability::of(&after, t, entry).covers(&after, t, c, entry, cost)? {
                able.remove(slot);
            }
        }
    }
    if let (Some((ability, _, chosen)), Some(source)) = (part, source)
        && spell.is_none()
        && ability.cost().mana.x > 0
    {
        let words = s.entry_words(entry);
        for card in able.one_per_stack().sorted(|card| card) {
            let x = x_of(s, t, chosen, card).expect("an object offered gives an X");
            if !covers_with(s, t, c.player, source, ability, words, (card, x))? {
                able.remove(card);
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
/// cost is paid. It is still there: an ability's mana payment leaves it ([`to_discard`]), and so does
/// a spell's ([`spell_part_payable`]).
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
