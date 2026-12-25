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
//! A spell with "you may sacrifice any number of [permanents]", which costs less for each
//! ([`CastingOption::ReducingSacrifice`]), takes the same steps for any way it is cast: the
//! permanents are chosen one at a time as the intention to pay is announced (see CR 601.2b),
//! each remembered on itself, each reduces the generic mana of the total cost (see CR 601.2f),
//! and all are sacrificed at once as the cost is paid (see CR 601.2h).
//!
//! [CR 702.119a]: https://yawgatog.com/resources/magic-rules/#R702119a
//! [CR 702.119b]: https://yawgatog.com/resources/magic-rules/#R702119b
//! [CR 702.119c]: https://yawgatog.com/resources/magic-rules/#R702119c
//! [CR 702.180a]: https://yawgatog.com/resources/magic-rules/#R702180a
//! [CR 702.180b]: https://yawgatog.com/resources/magic-rules/#R702180b

use crate::bitboard::Bitboard;
use crate::card::{
    Ability, AbilityKind, CastingOption, Castings, Chosen, CostAction, CostPart, Face, Filter,
    KeyedGrants, Measure, Prompt, Purpose, ReducedBy, ReducingKeyword, Types,
};
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt, Refusal};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _, Queue as _};
use crate::replacement::event::{self, Reason, Sink};
use crate::state::{
    CastKind, CastStep, Casting, Memo, Pending, StackEntry, StackItem, State, Zone,
};
use crate::table::{Capability, GameTable, OutletCost, outlet_part};
use vellum_kernel::memos::Link;

use super::costs::{Payability, total_cost};
use super::outlets::simulate;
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
    if costs.has_granted_emerge() {
        return given_emerge(face, costs);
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

/// The reduced cost of a cast for the emerge a rule change gave the spell, its cost the card's
/// mana cost. Out of line: only a game with such a rule comes here.
#[cold]
#[inline(never)]
fn given_emerge(face: &Face, costs: Castings) -> Option<Reduced> {
    // Its sacrifice reads no keyword grant.
    costs.paid(face, &KeyedGrants::NONE).find_map(of_option)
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

/// A face's "you may sacrifice any number of [filter]": the filter, and the generic mana each
/// permanent sacrificed takes off the cost.
pub(super) fn sacrifices(face: &Face) -> Option<(Filter, u8)> {
    face.casting.iter().find_map(|option| {
        if let CastingOption::ReducingSacrifice { filter, less } = *option {
            Some((filter, less))
        } else {
            None
        }
    })
}

/// [`sacrifices`] of the spell `entry`.
#[allow(clippy::disallowed_methods, reason = "the face being cast")]
fn sacrifices_of<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> Option<(Filter, u8)> {
    match entry.item {
        StackItem::Spell { card, face, .. } => sacrifices(t.def(card).face(face)),
        StackItem::Activated { .. } | StackItem::Triggered { .. } => None,
    }
}

/// The permanents `player` controls that `filter` accepts, which the spell in `spell` may
/// sacrifice.
fn sacrificeable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    filter: Filter,
) -> Bitboard<L::Slot> {
    let chosen = Chosen {
        zone: Zone::Battlefield,
        filter,
        other: false,
        measure: Measure::Count(1),
    };
    parts::candidates(s, t, player, spell, CostAction::Sacrifice, &chosen)
}

/// The permanents among `among` that could make mana by leaving the battlefield: by their own
/// mana ability ([`moves_itself`]), as an untapped Treasure, or as what an outlet mana ability
/// of the player sacrifices. Each pays for the spell or is sacrificed for it, not both.
fn spendable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    among: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    let own = among.filter(|slot| moves_itself(s, t, slot) && !s.object(slot).is_tapped());
    own | (among & outlet_fodder(s, t, player))
}

/// The permanents among `chosen`, chosen to be sacrificed for the spell, that the payment may
/// not spend, since each must still be there to be sacrificed (see CR 601.2h): those a mana
/// ability would move.
fn held<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    chosen: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    chosen.filter(|slot| moves_itself(s, t, slot)) | (chosen & outlet_fodder(s, t, player))
}

/// The permanents that a mana ability of another permanent `player` controls could sacrifice as
/// its cost, as "Sacrifice a creature: Add one mana of any color." does.
fn outlet_fodder<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    let mut fodder = Bitboard::EMPTY;
    if !t.can(Capability::PricedMana) {
        return fodder;
    }
    let mine = (s.in_zone(Zone::Battlefield)).filter(|slot| s.controller(slot) == player);
    for outlet in mine.sorted(|slot| slot) {
        for (_, ability) in s.abilities(t, outlet) {
            let ways = outlet_part(ability).into_iter().flat_map(OutletCost::ways);
            for (action, part) in ways.filter(|(action, _)| *action == CostAction::Sacrifice) {
                fodder |= parts::candidates(s, t, player, outlet, action, &part);
            }
        }
    }
    fodder
}

/// `spendable` in the order to give them up in, so that the mana that is hardest to replace is
/// kept longest: what only an outlet spends, then what pays mana to make mana, then the rest.
fn cheapest_first<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spendable: Bitboard<L::Slot>,
) -> Vec<L::Slot> {
    let mut order: Vec<L::Slot> = spendable.sorted(|slot| slot).into_iter().collect();
    vellum_kernel::sorting::by_key(&mut order, |&slot| {
        let mut moving = s
            .abilities(t, slot)
            .filter(|(_, a)| moves_its_source(a))
            .peekable();
        if moving.peek().is_none() {
            0
        } else if moving.all(|(_, a)| !a.cost().mana.is_zero()) {
            1
        } else {
            2
        }
    });
    order
}

/// Whether the spell can be paid for by sacrificing `free`, which takes no mana away, and then
/// as many of `spendable` as it takes, one after another.
fn completes<L: Layout>(
    free: Bitboard<L::Slot>,
    spendable: &[L::Slot],
    mut payable: impl FnMut(Bitboard<L::Slot>) -> Result<bool, Full>,
) -> Result<bool, Full> {
    let mut set = free;
    if payable(set)? {
        return Ok(true);
    }
    for &slot in spendable {
        if !set.contains(slot) {
            set.insert(slot);
            if payable(set)? {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// The casting `c` with the reduction the permanents `chosen` give its spell, `less` each.
fn reduced_by_sacrificing<L: Layout>(
    s: &State<L>,
    c: &Casting<L>,
    less: u8,
    chosen: Bitboard<L::Slot>,
) -> Result<Casting<L>, Full> {
    let by = u64::from(less).saturating_mul(s.count_objects(chosen));
    let mut reduced = *c;
    reduced.activation_reduction = L::Mana::try_from_u64(by).ok_or(Full::here())?;
    Ok(reduced)
}

/// Whether the casting `c` can be paid for with `chosen` sacrificed, `less` off for each. A
/// chosen permanent may still tap for mana first (see CR 601.2g), unless its mana ability
/// would move it.
fn payable_sacrificing<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    less: u8,
    chosen: Bitboard<L::Slot>,
) -> Result<bool, Full> {
    let entry = top(s);
    let reduced = reduced_by_sacrificing(s, c, less, chosen)?;
    let cost = total_cost(s, t, entry, &reduced)?;
    let kept = held(s, t, c.player, chosen);
    Payability::of(s, t, entry)
        .excluding(kept)
        .covers(s, t, &reduced, entry, cost)
}

/// The permanents that may be chosen next: those with which the spell can still be paid for,
/// sacrificing as well every other one that keeps its mana and as many of the rest as it takes
/// ([`completes`]). So the casting can always be completed.
fn offered<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    less: u8,
    chosen: Bitboard<L::Slot>,
    left: Bitboard<L::Slot>,
) -> Result<Bitboard<L::Slot>, Full> {
    if payable_sacrificing(s, t, c, less, chosen | left)? {
        return Ok(left);
    }
    let spend = spendable(s, t, c.player, left);
    let free = left & !spend;
    let order = cheapest_first(s, t, spend);
    let payable = |set| payable_sacrificing(s, t, c, less, set);
    let mut able = Bitboard::EMPTY;
    if !free.is_empty() && completes::<L>(chosen | free, &order, payable)? {
        able |= free;
    }
    for &candidate in &order {
        let mut set = chosen | free;
        set.insert(candidate);
        if completes::<L>(set, &order, payable)? {
            able.insert(candidate);
        }
    }
    Ok(able)
}

/// The question of one more permanent to sacrifice, with the end once the cost can be paid as
/// it stands. Its count names the kind of permanent for the prompt's words: the card types of
/// a filter of types, [`u16::MAX`] for nonland permanents and [`u16::MAX`] - 1 for any other.
/// Until the end is offered it asks for one, so that a pick of it answers.
fn sacrificing_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    (filter, less): (Filter, u8),
) -> Result<Decision<L>, Full> {
    let spell = top(s).spell().expect("a spell");
    let chosen = s.reductions_chosen(spell);
    let left = sacrificeable(s, t, c.player, spell.slot, filter) & !chosen;
    let able = offered(s, t, c, less, chosen, left)?;
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for slot in crate::engine::collapse(s, able).sorted(|slot| slot) {
        list.push(Opt::Object(slot))?;
    }
    let done = payable_sacrificing(s, t, c, less, chosen)?;
    if done {
        list.push(Opt::Done)?;
    }
    let kind = if let Filter::Types(types) = filter {
        types.0
    } else if matches!(filter, Filter::Not(&Filter::Types(Types::LAND))) {
        u16::MAX
    } else {
        u16::MAX - 1
    };
    let most = if done {
        u16::try_from(s.count_objects(left)).unwrap_or(u16::MAX)
    } else {
        1
    };
    Ok(Decision::options(
        c.player,
        DecisionKind::ChooseUpTo,
        list,
        Prompt::new(Purpose::Sacrifice).most(most).count(kind),
    ))
}

/// Why `player` can't cast the card in `slot`, whose cast may sacrifice permanents, if they
/// can't: sacrificing every one that keeps its mana, and then the rest one after another, never
/// leaves the cost payable. `tries` is as for [`refusal`].
#[cold]
#[inline(never)]
pub(super) fn sacrificing_refusal<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    (filter, less): (Filter, u8),
    tries: impl Fn(u64, Bitboard<L::Slot>) -> Option<Refusal<L>>,
) -> Option<Refusal<L>> {
    let all = sacrificeable(s, t, player, slot, filter);
    let with = |chosen: Bitboard<L::Slot>| {
        tries(
            u64::from(less).saturating_mul(s.count_objects(chosen)),
            held(s, t, player, chosen),
        )
    };
    let spend = spendable(s, t, player, all);
    let mut set = all & !spend;
    let mut refused = with(set)?;
    for slot in cheapest_first(s, t, spend) {
        set.insert(slot);
        refused = with(set)?;
    }
    Some(refused)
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
pub(super) fn moves_itself<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.abilities(t, slot).any(|(_, a)| moves_its_source(a))
}

/// Whether `a` is a mana ability whose cost moves the permanent it is on.
fn moves_its_source(a: &Ability) -> bool {
    a.kind() == AbilityKind::Mana
        && a.cost().parts().iter().any(|part| {
            matches!(
                part,
                CostPart::This(
                    CostAction::Sacrifice | CostAction::ReturnToHand | CostAction::Exile
                )
            )
        })
}

/// The permanent `slot` as something the mana payment may not spend: a creature chosen for
/// harmonize, which must still be untapped to be tapped for the cost (see CR 702.180b), and
/// for emerge itself if a mana ability would move it ([`held`]), else nothing.
fn kept_slot<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    keyword: ReducingKeyword,
    slot: L::Slot,
) -> Bitboard<L::Slot> {
    let chosen = Bitboard::single(slot);
    if matches!(keyword.action(), CostAction::Tap) {
        chosen
    } else {
        held(s, t, player, chosen)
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
    let Some(spell) = entry.spell() else {
        return Bitboard::EMPTY;
    };
    if sacrifices_of(t, entry).is_some() {
        return held(s, t, entry.controller(), s.reductions_chosen(spell));
    }
    let Some((keyword, _)) = of_entry(t, entry) else {
        return Bitboard::EMPTY;
    };
    match s.chosen_for_reduction(spell) {
        Some(slot) => kept_slot(s, t, entry.controller(), keyword, slot),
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
    let candidates = candidates(s, t, player, slot, reduced);
    if candidates.is_empty() {
        return Some(refused);
    }
    // The reduction is read with the spell on the stack (see CR 601.2a and see CR 601.2f). A
    // creature whose power counts the cards of graveyards can be smaller then than while the
    // card is still in one. A mana value doesn't change so.
    let announced = match keyword.measure() {
        ReducedBy::ManaValue => None,
        ReducedBy::Power => {
            let moved = simulate(s, t, |after, sink| {
                event::move_one_by(after, t, sink, player, slot, Zone::Stack, Reason::Cast)
            });
            // Without room for the copy, the cast itself finds the layout full.
            moved.ok()
        }
    };
    let announced = announced.as_ref().unwrap_or(s);
    for candidate in candidates.sorted(|slot| slot) {
        // A candidate whose reduction pays leaves nothing refused.
        let by = amount(announced, t, keyword, candidate);
        refused = tries(by, kept_slot(s, t, player, keyword, candidate))?;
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
        let kept = kept_slot(s, t, c.player, keyword, candidate);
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
            cost = target_costs::raised(cost, raise);
        }
        let kept = kept_slot(s, t, c.player, keyword, candidate);
        if (Payability::of(s, t, entry).excluding(kept)).covers(s, t, &with, entry, cost)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether the spell being cast by `c`, `entry`, may be paid for once permanents are chosen to
/// reduce its cost, with `raise` more mana for what it targets: what its choice of targets reads,
/// since they are chosen first. Of a spell that may sacrifice permanents, only the life is
/// checked, as how many it sacrifices is still open.
#[cold]
#[inline(never)]
pub(super) fn may_pay<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    raise: i64,
) -> Result<bool, Full> {
    if sacrifices_of(t, entry).is_some() {
        return Ok(super::target_life::covers(s, t, entry, c, 0));
    }
    pays(s, t, c, entry, raise)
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
    if let Some(sacrifice) = sacrifices_of(t, top(s)) {
        return sacrificing_decision(s, t, c, sacrifice);
    }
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
    vellum_kernel::sorting::by_key(&mut by_power, |&(power, _)| std::cmp::Reverse(power));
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
/// if it is a spell cast for one and none is chosen yet, or for one more permanent it may
/// sacrifice while any is left. Harmonize asks nothing when its caster
/// controls no untapped creature: its cost is then paid in full. Returns whether it asked.
#[cold]
#[inline(never)]
pub(super) fn ask<L: Layout>(s: &mut State<L>, t: &GameTable, c: &Casting<L>) -> bool {
    let entry = top(s);
    if !matches!(c.kind, CastKind::Spell(_)) {
        return false;
    }
    let Some(spell) = entry.spell() else {
        return false;
    };
    if let Some((filter, _)) = sacrifices_of(t, entry) {
        let chosen = s.reductions_chosen(spell);
        if (sacrificeable(s, t, c.player, spell.slot, filter) & !chosen).is_empty() {
            return false;
        }
    } else {
        let Some(reduced) = of_entry(t, entry) else {
            return false;
        };
        if s.chosen_for_reduction(spell).is_some()
            || (reduced.0.up_to() && candidates(s, t, c.player, spell.slot, reduced).is_empty())
        {
            return false;
        }
    }
    let mut c = *c;
    c.step = CastStep::Reduced;
    s.ask(Pending::Casting(c));
    true
}

/// Chooses the object answered for the reduced cost, if one was: it remembers the spell, and
/// its mana value or power becomes the spell's cost reduction. Nothing moves or taps yet.
/// Harmonize's end ([`Opt::Done`]) chooses none, and the full cost is paid. Returns whether
/// the answer was a permanent to sacrifice, after which another may be asked for.
#[cold]
#[inline(never)]
pub(super) fn choose<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &mut Casting<L>,
    option: Option<Opt<L>>,
    object: Option<L::Slot>,
) -> Result<bool, Full> {
    let ((Some(Opt::Object(slot)), _) | (_, Some(slot))) = (option, object) else {
        return Ok(false);
    };
    let entry = top(s);
    let spell = entry.spell().expect("a spell cast for its reduced cost");
    if let Some((_, less)) = sacrifices_of(t, entry) {
        // One token of a stack is chosen at a time.
        let slot = crate::zones::tokens::stack::split_one(s, sink, slot)?;
        s.remember(slot, Memo::ReducedWith(Link::to(spell)))?;
        *c = reduced_by_sacrificing(s, c, less, s.reductions_chosen(spell))?;
        return Ok(true);
    }
    let (keyword, _) = of_entry(t, entry).expect("a spell cast for its reduced cost");
    *c = reduced_by(s, t, c, keyword, slot)?;
    s.remember(slot, Memo::ReducedWith(Link::to(spell)))?;
    Ok(false)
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
    if sacrifices_of(t, entry).is_some()
        && let Some(spell) = entry.spell()
    {
        let chosen = s.reductions_chosen(spell);
        if chosen.is_empty() {
            return Ok(());
        }
        let mut game = Game::new(s, t, sink);
        let permanents = game.state().permanents_in(chosen);
        return crate::actions::sacrifice::sacrifice_all(&mut game, permanents);
    }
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
