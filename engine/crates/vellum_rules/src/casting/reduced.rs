//! Emerge (CR 702.119) and harmonize (CR 702.180): the object a spell's reduced cost
//! sacrifices or taps is chosen before the total cost is found, its mana value or power
//! reduces that cost, and it is sacrificed or tapped with the rest of the cost once the mana is
//! paid.
//!
//! Implements: CR 702.119, CR 702.180
//!
//! Per [CR 702.119a], "Emerge represents two static abilities that function while the spell with
//! emerge is on the stack. 'Emerge [cost]' means 'You may cast this spell by paying [cost]
//! and sacrificing a creature rather than paying its mana cost' and 'If you chose to pay this
//! spell's emerge cost, its total cost is reduced by an amount of generic mana equal to the
//! sacrificed creature's mana value.'" Per [CR 702.119b], "'Emerge from [quality] [cost]' means
//! 'You may cast this spell by paying [cost] and sacrificing a [quality] permanent rather than
//! paying its mana cost'".
//!
//! Per [CR 702.119c], "You choose which permanent to sacrifice as you choose to pay a spell's
//! emerge cost (see rule 601.2b), and you sacrifice that permanent as you pay the total cost
//! (see rule 601.2h)." So the steps follow the casting rules' order: the permanent is chosen
//! ([`CastStep::Reduced`]) and remembered on it ([`Memo::ReducedWith`]), its mana value
//! reduces the total cost (see CR 601.2f), mana abilities are activated (see CR 601.2g),
//! which may tap the chosen permanent, and it is sacrificed as the cost is paid (see
//! CR 601.2h, [`pay`]).
//!
//! Per [CR 702.180a], "“You may cast this card from your graveyard by paying [cost] and
//! tapping up to one untapped creature you control rather than paying this spell’s mana
//! cost,” “If you cast this spell using its harmonize ability, its total cost is reduced by an
//! amount of generic mana equal to the tapped creature’s power,” and “If the harmonize cost
//! was paid, exile this card instead of putting it anywhere else any time it would leave the
//! stack.”" Per [CR 702.180b], "You choose which creature to tap as you choose to pay a
//! spell’s harmonize cost (see rule 601.2b), and then tap that creature as you pay the total
//! cost." Harmonize follows emerge's steps with a tap for the sacrifice, and its creature may
//! be none. The chosen creature can't tap for mana for the spell, since it must still be
//! untapped to be tapped for the cost. The reduction is of generic mana alone, so a creature
//! of great power reduces only the generic part, and one of 0 or less power reduces nothing.
//! The exile is started as the spell is put on the stack (`stack::begin_graveyard_cast`).
//!
//! [CR 702.119a]: https://yawgatog.com/resources/magic-rules/#R702119a
//! [CR 702.119b]: https://yawgatog.com/resources/magic-rules/#R702119b
//! [CR 702.119c]: https://yawgatog.com/resources/magic-rules/#R702119c
//! [CR 702.180a]: https://yawgatog.com/resources/magic-rules/#R702180a
//! [CR 702.180b]: https://yawgatog.com/resources/magic-rules/#R702180b

use crate::bitboard::Bitboard;
use crate::card::{
    AbilityKind, CastingOption, Castings, Chosen, CostAction, CostPart, Face, ManaCost, Prompt,
    Purpose, ReducedBy, ReducingKeyword,
};
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt, Refusal};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _, Queue as _};
use crate::replacement::event::Sink;
use crate::state::{CastKind, CastStep, Casting, Memo, Pending, StackEntry, StackItem, State};
use crate::table::GameTable;
use vellum_kernel::memos::Link;

use super::costs::{Payability, total_cost};
use super::parts;
use super::steps::top;
use super::targets::costs as target_costs;

/// A reduced cost: its keyword and the part that chooses its object.
pub(super) type Reduced = (ReducingKeyword, &'static Chosen);

/// The reduced cost among `costs`: its keyword, and the part that sacrifices or taps with one
/// object its filter accepts, a creature or, for "emerge from [quality]", one of that quality.
/// None without emerge or harmonize, which a face prints or an effect gives.
#[inline]
pub(super) fn reduced(face: &Face, costs: Castings) -> Option<Reduced> {
    if costs.is_empty() {
        return None;
    }
    if costs.has_granted_harmonize() {
        return given_harmonize(face);
    }
    costs.listed(face).find_map(of_option)
}

/// The reduced cost of a cast for the harmonize an effect gave the card, its cost the card's mana
/// cost. Out of line: only a game with such an effect comes here.
#[cold]
#[inline(never)]
fn given_harmonize(face: &Face) -> Option<Reduced> {
    of_option(CastingOption::harmonize(face.cost))
}

/// The keyword of `option`, if it is a reduced cost, and the part that chooses its object.
#[inline]
fn of_option(option: CastingOption) -> Option<Reduced> {
    let CastingOption::Reduced { keyword, parts, .. } = option else {
        return None;
    };
    parts.iter().find_map(|part| {
        if let CostPart::Chosen(action, chosen) = part
            && *action == keyword.action()
        {
            Some((keyword, chosen))
        } else {
            None
        }
    })
}

/// The reduced cost of the spell `entry`, if it is a spell cast for one.
#[inline]
#[allow(clippy::disallowed_methods, reason = "the face being cast")]
fn of_entry<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> Option<Reduced> {
    match entry.item {
        StackItem::Spell {
            card, face, costs, ..
        } => reduced(t.def(card).face(face), costs),
        StackItem::Activated { .. } | StackItem::Triggered { .. } => None,
    }
}

/// `cost` reduced by `by`, the mana value or power of the object chosen for a reduced cost,
/// in its generic mana alone and never below {0} ([CR 601.2f]): "If the mana component of the
/// total cost is reduced to nothing by cost reduction effects, it is considered to be {0}. It
/// can't be reduced to less than {0}." Harmonize's colored mana is never reduced.
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
#[inline]
pub(super) fn reduce(cost: ManaCost<u64>, by: u64) -> ManaCost<u64> {
    if cost.hybrid.has_monocolored() {
        return crate::mana::reduced_cost(cost, cost.generic, by, 0);
    }
    ManaCost {
        generic: cost.generic.saturating_sub(by),
        ..cost
    }
}

/// How much the object in `slot` reduces a cost of `keyword`: its mana value for emerge, its
/// power for harmonize, where a power less than 0 reduces nothing.
fn amount<L: Layout>(s: &State<L>, t: &GameTable, keyword: ReducingKeyword, slot: L::Slot) -> u64 {
    match keyword.measure() {
        ReducedBy::ManaValue => s.mana_value(t, slot),
        ReducedBy::Power => s.derived(slot).power.to_i64().max(0).unsigned_abs(),
    }
}

/// Whether a mana ability of the permanent in `slot` would move it as its cost: a Treasure's
/// or Lotus Petal's sacrifice. Such an ability may not pay for the spell that permanent is
/// chosen to emerge, since the permanent must still be there to be sacrificed (CR 601.2h).
/// The permanent's other mana abilities may, so a permanent with both kinds is not spent at
/// all, which keeps the payment legal at the price of a payment no card yet needs.
fn moves_itself<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.abilities(t, slot).any(|(_, a)| {
        a.kind() == AbilityKind::Mana
            && a.cost().parts().iter().any(|part| {
                matches!(
                    part,
                    CostPart::This(
                        CostAction::Sacrifice | CostAction::ReturnToHand | CostAction::Exile
                    )
                )
            })
    })
}

/// The permanent `slot` as something the mana payment may not spend: a creature chosen for
/// harmonize, which must still be untapped to be tapped for the cost (see CR 702.180b), and
/// for emerge itself if a mana ability of it would move it ([`moves_itself`]), else nothing.
fn kept_slot<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    keyword: ReducingKeyword,
    slot: L::Slot,
) -> Bitboard<L::Slot> {
    if matches!(keyword.action(), CostAction::Tap) || moves_itself(s, t, slot) {
        Bitboard::single(slot)
    } else {
        Bitboard::EMPTY
    }
}

/// What the payment of the spell `entry` may not spend because it is chosen for the spell's
/// reduced cost ([`kept_slot`]). Read only in a game where a spell's cost can move a permanent.
#[cold]
#[inline(never)]
pub(super) fn kept<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
) -> Bitboard<L::Slot> {
    let (Some(spell), Some((keyword, _))) = (entry.spell(), of_entry(t, entry)) else {
        return Bitboard::EMPTY;
    };
    match s.chosen_for_reduction(spell) {
        Some(slot) => kept_slot(s, t, keyword, slot),
        None => Bitboard::EMPTY,
    }
}

/// The permanents `player` controls that the part `chosen` of the card in `slot` accepts.
fn candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    (keyword, chosen): Reduced,
) -> Bitboard<L::Slot> {
    parts::candidates(s, t, player, slot, keyword.action(), chosen)
}

/// Why `player` can't cast the card in `slot` for its reduced cost `reduced`, if they can't:
/// no permanent the part accepts leaves the rest of the cost payable, and, for harmonize's
/// "up to one", neither does choosing none. `tries` says why the cost is refused with a
/// reduction of the given amount, never spending the given permanents. An emerge candidate's
/// own mana counts, as it may tap for mana before it is sacrificed (see CR 601.2g).
#[cold]
#[inline(never)]
pub(super) fn refusal<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    reduced: Reduced,
    tries: impl Fn(u64, Bitboard<L::Slot>) -> Option<Refusal<L>>,
) -> Option<Refusal<L>> {
    let (keyword, _) = reduced;
    let mut refused = Refusal::Cost;
    if keyword.up_to() {
        refused = tries(0, Bitboard::EMPTY)?;
    }
    for candidate in candidates(s, t, player, slot, reduced).sorted(|slot| slot) {
        // A candidate whose reduction pays leaves nothing refused.
        let by = amount(s, t, keyword, candidate);
        refused = tries(by, kept_slot(s, t, keyword, candidate))?;
    }
    Some(refused)
}

/// The casting `c` with the reduction the permanent in `slot` gives its spell.
fn reduced_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    keyword: ReducingKeyword,
    slot: L::Slot,
) -> Result<Casting<L>, Full> {
    let mut reduced = *c;
    reduced.activation_reduction =
        L::Mana::try_from_u64(amount(s, t, keyword, slot)).ok_or(Full::here())?;
    Ok(reduced)
}

/// The permanents that may be chosen for the reduced cost: those the part accepts whose
/// reduction leaves the rest of the cost payable, so the casting can always be completed.
fn choices<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    reduced: Reduced,
) -> Result<Bitboard<L::Slot>, Full> {
    let entry = top(s);
    let (keyword, _) = reduced;
    let spell = entry.spell().expect("a spell").slot;
    let mut able = Bitboard::EMPTY;
    for candidate in candidates(s, t, c.player, spell, reduced).sorted(|slot| slot) {
        let reduced = reduced_by(s, t, c, keyword, candidate)?;
        let cost = total_cost(s, t, entry, &reduced)?;
        let kept = kept_slot(s, t, keyword, candidate);
        let payability = Payability::of(s, t, entry).excluding(kept);
        if payability.covers(s, t, &reduced, entry, cost)? {
            able.insert(candidate);
        }
    }
    Ok(able)
}

/// Whether the spell `entry`, cast with the X it has, can be paid for once some permanent is
/// chosen for its reduced cost: what the choice of X reads, since X is announced first (see
/// CR 601.2b). `raise` is what its targets add to the cost. False for any other spell.
#[cold]
#[inline(never)]
pub(super) fn pays<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    raise: i64,
) -> Result<bool, Full> {
    let Some(reduced) = of_entry(t, entry) else {
        return Ok(false);
    };
    let (keyword, _) = reduced;
    let spell = entry.spell().expect("a spell").slot;
    for candidate in candidates(s, t, c.player, spell, reduced).sorted(|slot| slot) {
        let with = reduced_by(s, t, c, keyword, candidate)?;
        let mut cost = total_cost(s, t, entry, &with)?;
        if raise != 0 {
            cost.generic = target_costs::add(cost.generic, raise);
        }
        let kept = kept_slot(s, t, keyword, candidate);
        if (Payability::of(s, t, entry).excluding(kept)).covers(s, t, &with, entry, cost)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The question of [`CastStep::Reduced`], asked right after the way to cast is chosen and
/// before any payment. Emerge's is Arena's "Select an artifact to sacrifice.", one object.
/// Harmonize's lists its creatures by greatest power first, then the end, "none", last
/// ([`Purpose::TapCost`]), so that its first option takes the greatest reduction. "None" is
/// left out when the full cost could not be paid.
pub(super) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<Decision<L>, Full> {
    let reduced = of_entry(t, top(s)).expect("a spell cast for its reduced cost");
    let able = choices(s, t, c, reduced)?;
    let (keyword, _) = reduced;
    if !keyword.up_to() {
        return Ok(Decision {
            player: c.player,
            decider: c.player,
            kind: DecisionKind::ChooseObject,
            candidates: Candidates::Objects(able),
            prompt: Prompt::new(Purpose::Sacrifice).most(1),
            about: Bitboard::EMPTY,
            filter: None,
        });
    }
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    let mut by_power: Vec<(u64, L::Slot)> = able
        .sorted(|slot| slot)
        .into_iter()
        .map(|slot| (amount(s, t, keyword, slot), slot))
        .collect();
    by_power.sort_by_key(|&(power, _)| std::cmp::Reverse(power));
    for (_, slot) in by_power {
        list.push(Opt::Object(slot))?;
    }
    // None is offered only where the full cost is payable, so the casting can be completed.
    let entry = top(s);
    if Payability::of(s, t, entry).covers(s, t, c, entry, total_cost(s, t, entry, c)?)? {
        list.push(Opt::Done)?;
    }
    Ok(Decision::options(
        c.player,
        DecisionKind::ChooseUpTo,
        list,
        Prompt::new(Purpose::TapCost).most(1),
    ))
}

/// Asks for the object for the reduced cost of the casting `c`'s spell ([`CastStep::Reduced`]),
/// if it is a spell cast for one and none is chosen yet. Harmonize asks nothing when its caster
/// controls no untapped creature: its cost is then paid in full. Returns whether it asked.
#[cold]
#[inline(never)]
pub(super) fn ask<L: Layout>(s: &mut State<L>, t: &GameTable, c: &Casting<L>) -> bool {
    let entry = top(s);
    if !matches!(c.kind, CastKind::Spell { .. }) {
        return false;
    }
    let Some(reduced) = of_entry(t, entry) else {
        return false;
    };
    let Some(spell) = entry.spell() else {
        return false;
    };
    if s.chosen_for_reduction(spell).is_some()
        || (reduced.0.up_to() && candidates(s, t, c.player, spell.slot, reduced).is_empty())
    {
        return false;
    }
    let mut c = *c;
    c.step = CastStep::Reduced;
    s.ask(Pending::Casting(c));
    true
}

/// Chooses the object answered for the reduced cost, if one was: it remembers the spell, and
/// its mana value or power becomes the spell's cost reduction. Nothing moves or taps yet.
/// Harmonize's end ([`Opt::Done`]) chooses none, and the full cost is paid.
#[cold]
#[inline(never)]
pub(super) fn choose<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
    option: Option<Opt<L>>,
    object: Option<L::Slot>,
) -> Result<(), Full> {
    let ((Some(Opt::Object(slot)), _) | (_, Some(slot))) = (option, object) else {
        return Ok(());
    };
    let entry = top(s);
    let (keyword, _) = of_entry(t, entry).expect("a spell cast for its reduced cost");
    let spell = entry.spell().expect("a spell cast for its reduced cost");
    *c = reduced_by(s, t, c, keyword, slot)?;
    s.remember(slot, Memo::ReducedWith(Link::to(spell)))
}

/// Sacrifices or taps the permanent chosen for the reduced cost of the spell being cast, as
/// the total cost is paid once its mana is (see CR 601.2h). A spell cast any other way, or
/// for harmonize with no creature chosen, pays nothing here. The chosen permanent cannot leave
/// or be tapped before then: no mana ability that would move it pays for the spell, nor any
/// of a creature chosen for harmonize ([`kept`]), and nothing else happens while a spell is
/// cast.
#[cold]
#[inline(never)]
pub(super) fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
) -> Result<(), Full> {
    let entry = top(s);
    let Some((keyword, chosen)) = of_entry(t, entry) else {
        return Ok(());
    };
    let Some(spell) = entry.spell() else {
        return Ok(());
    };
    let Some(slot) = s.chosen_for_reduction(spell) else {
        debug_assert!(
            keyword.up_to(),
            "the permanent chosen for the emerge cost left"
        );
        return Ok(());
    };
    let action = keyword.action();
    parts::pay_with_all(s, t, sink, action, chosen, c.player, Bitboard::single(slot))?;
    // A tapped creature stays where it is, and so would its memo of the spell.
    if !matches!(action, CostAction::Sacrifice) {
        s.forget_reduced(spell);
    }
    Ok(())
}
