//! Candidate values for `DecisionKind::X` (see [CR 601.2b]), with compact canonical options
//! when a `Large` state can pay more than 63 for X.
//!
//! Implements: none. Enumerates legal X choices for `casting::steps`.
//!
//! [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b

use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::card::{Ability, CostAction, Face, Measure, ModePicks};
use crate::continuous::spell_cost::{Raise, SpellCosts};
use crate::continuous::{ability_cost, rule_change};
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::mana;
use crate::state::{Casting, StackEntry, StackItem, State};
use crate::table::{Capability, GameTable};

mod cover;
mod protected;
mod values;

pub(super) use cover::{counters_cover_x, resources_cover_x};
use cover::{life_covers, resources_taking_x, spell_life_beside_x};
use values::{canonical_x_values, find_max_x};

use super::costs::{
    Payability, defined_x, spent_by_entry, total_cost, total_cost_raised, with_aimed_increase,
    within_x_max, x_range_start,
};
use super::graveyard;
use super::parts;
use super::steps::top;
use super::targets::{
    Itself, aimed, costs as target_costs, specs_fillable, targetable, x::XTargets,
};

/// Upper bound for X search in `Large`, matching `Large::ManaSupply`'s `i64::MAX` cap.
const MAX_X_CAP: u64 = i64::MAX as u64;

/// [`x_options_with`] the modes the spell or ability on top of the stack has chosen, if any.
pub(super) fn x_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    x_options_with(s, t, c, s.entry_modes(top(s)), false)
}

/// `least`, raised as the permission to cast the spell from the top of a library asks, and past
/// the values of its X that a rule stops (see CR 601.3).
#[inline]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn raised_least<L: Layout>(s: &State<L>, t: &GameTable, c: &Casting<L>, least: u64) -> u64 {
    let StackItem::Spell {
        object,
        card,
        face,
        costs,
        ..
    } = top(s).item
    else {
        return least;
    };
    let face = t.def(card).face(face);
    let least =
        if c.from == crate::state::Zone::Library && !c.resolving() && costs.added_way().is_none() {
            let asked = super::legal::library_least_x(s, t, c.player, object.slot, face, true);
            least.max(u64::from(asked.unwrap_or(0)))
        } else {
            least
        };
    if t.can(Capability::DynamicCastLimit) && face.cost.x > 0 {
        rule_change::least_allowed_x(s, t, c.player, face, least)
    } else {
        least
    }
}

/// Whether what the optional costs of the spell `entry` ask for by its X can be paid with `x`. An
/// ability has no such costs.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn added_parts_cover_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    x: u64,
) -> Result<bool, Full> {
    let StackItem::Spell {
        card, face, costs, ..
    } = entry.item
    else {
        return Ok(true);
    };
    let Some(object) = entry.object().filter(|_| !costs.is_empty()) else {
        return Ok(true);
    };
    let (slot, face, words) = (object.slot, t.def(card).face(face), s.entry_words(entry));
    Ok(parts::x_payable(s, t, c.player, slot, face, costs, x)?
        && parts::among_counters_x_covers(s, t, c.player, slot, face, costs, words, x))
}

/// The X values the payment can still cover, with convoke and improvise, from the least allowed.
/// Those for a modal spell leave the modes `picks` their targets. With `first`, one value may stand
/// for all of them, which says only whether there is any.
///
/// When a `Large` state can pay more than 63 for X, emits a compact canonical set of at most
/// 64 values (`0..=32`, powers of 2 / powers of 10 up to `max_x`, `max_x / 2`, and `max_x`)
/// so neither search nor preview enumerates every integer up to `max_x`.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(super) fn x_options_with<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    picks: ModePicks,
    first: bool,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let entry = top(s);
    let least = u64::from(match entry.item {
        StackItem::Spell {
            card, face, costs, ..
        } => x_range_start(t.def(card).face(face), costs, t.keyed_grants(), c.free()).unwrap_or(0),
        // "X can't be 0" on an ability (see CR 107.3a).
        StackItem::Activated { .. } | StackItem::Triggered { .. } => {
            entry.ability_in(t).map_or(0, vellum_card::Ability::least_x)
        }
    });
    let least = least.max(ability_cost::least_loyalty_x(s, t, c.player, entry));
    let least = raised_least(s, t, c, least);
    let payability = Payability::of(s, t, entry);
    let resources = resources_taking_x(t, entry);
    let spell_life = spell_life_beside_x(s, t, c, entry);
    let spell = match entry.item {
        StackItem::Spell {
            card, face, costs, ..
        } => Some((
            t.def(card).face(face),
            entry.object().map(|o| o.slot),
            costs,
        )),
        StackItem::Activated { .. } | StackItem::Triggered { .. } => None,
    };
    let flash_max = match (spell, entry.object()) {
        (Some((face, _, _)), Some(object))
            if t.can(Capability::FlashConditions) && !c.resolving() =>
        {
            // The spell itself is on the stack by now (see CR 601.2a).
            super::timing::flash_x_max(s, t, c.player, object.slot, face, 1)
        }
        _ => None,
    };
    // {0} rather than a cycling cost with {X} makes X 0 (see CR 107.3b), and a larger X is paid as
    // printed.
    let zero_is_free = super::cost_choice::offered_free(s, t, entry).is_some();
    let defines_x = spell.is_some_and(|(face, ..)| face.defined_x().is_some());
    // The targets that an ability may choose may change its cost.
    let aims = aimed::may_price(t, c, entry);
    let pay_raised = |x: u64, raise: Raise| -> Result<bool, Full> {
        if flash_max.is_some_and(|max| x > u64::from(max)) {
            return Ok(false);
        }
        if let Some((face, slot, costs)) = spell
            && !within_x_max(s, t, c.player, slot, face, costs, x)?
        {
            return Ok(false);
        }
        if let Some(cost) = resources
            && !resources_cover_x(s, t, c.player, entry.object().map(|o| o.slot), cost, x)
        {
            return Ok(false);
        }
        if !added_parts_cover_x(s, t, c, entry, x)? {
            return Ok(false);
        }
        if spell_life.is_some_and(|life| !life_covers(s, t, c.player, x.saturating_add(life))) {
            return Ok(false);
        }
        if c.from_graveyard_permission()
            && !graveyard::still_permits(s, t, c.player, entry, u8::try_from(x).unwrap_or(u8::MAX))
        {
            return Ok(false);
        }
        let Some(x_count) = L::Count::try_from_u64(x) else {
            return Ok(false);
        };
        let mut probe = entry.clone();
        probe.x = x_count;
        if defines_x
            && let Some(life) = super::life_for_mana::owed(s, t, &probe)
            && !crate::game::life::can_pay_to_cast(s, t, c.player, life)
        {
            return Ok(false);
        }
        let mut c = Casting {
            target_life: raise.life,
            ..*c
        };
        if zero_is_free && x == 0 {
            c.pay_nothing();
        }
        let c = &with_aimed_increase(s, t, &c, raise.added)?;
        let cost = match total_cost_raised(s, t, &probe, c, 0, raise.mana) {
            Ok(cost) => cost,
            // A small layout has no room for so many hybrid symbols, which stand for an X that mana
            // of two colors may pay for. A large one does, so this X may still be payable there.
            Err(full)
                if std::mem::size_of::<L::Count>() == 1
                    && t.can(Capability::SpendOnlyOnX)
                    && spell.is_some_and(|(face, ..)| face.x_colors().is_some()) =>
            {
                return Err(full);
            }
            Err(_) => return Ok(false),
        };
        // The cost of a spell has the raise already.
        let cost = target_costs::raised(cost, i64::from(aims) * raise.lowered());
        if payability.covers(s, t, c, &probe, cost)? {
            return Ok(true);
        }
        // Emerge's and harmonize's object is chosen after X and reduces the cost too.
        Ok(t.can(Capability::UsesPermanentToCast)
            && super::reduced::pays(s, t, c, &probe, raise.mana)?)
    };
    let pay_at = |x: u64, raise: Raise| {
        if aims {
            aimed::some_payable(s, t, c, entry, (picks, x), &mut |raise| {
                pay_raised(x, raise)
            })
        } else {
            pay_raised(x, raise)
        }
    };

    let defined = match spell {
        Some((face, Some(slot), _)) => defined_x::values(s, t, c.player, slot, face)?,
        _ => None,
    };
    if t.can(Capability::XTargets)
        && let StackItem::Spell {
            card, face, costs, ..
        } = entry.item
        && let (face, itself) = (t.def(card).face(face), Itself::top(entry))
        && let Some(targets) = XTargets::of(s, t, face, costs, c.player, itself)
            .or_else(|| XTargets::of_modes(s, t, face, costs, picks, c.player, itself))
    {
        if let Some(values) = defined {
            let probe = rule_change::CastProbe::new();
            return defined_x::options(s, t, c.player, face, values, &|x| {
                targets.allows(x, &probe, &mut |raise| pay_at(x, raise))
            });
        }
        return targeted_x_options(&targets, least, first, pay_at);
    }
    if matches!(entry.item, StackItem::Activated { .. })
        && let Some(ability) = entry.ability_in(t)
        && let Some((_, chosen)) = ability.cost().exactly_x()
    {
        if chosen.measure == Measure::TotalManaValueX {
            return exact_total_options(s, t, c, ability, least, |x| pay_at(x, Raise::NONE));
        }
        return exactly_x_options(s, t, c, ability, least, |x| pay_at(x, Raise::NONE));
    }
    // An ability's targets that X counts or compares with leave the same gaps as a spell's, and
    // an X larger than the number of legal targets can't be announced (see CR 601.2c, and see
    // CR 602.2b, which applies it to an ability).
    if t.can(Capability::XTargets)
        && matches!(entry.item, StackItem::Activated { .. })
        && let Some(ability) = entry.ability_in(t)
        && let Some(targets) = XTargets::of_ability(
            s,
            t,
            ability,
            c.player,
            Itself::top(entry),
            entry.source(),
            s.entry_words(entry),
        )
    {
        return targeted_x_options(&targets, least, false, pay_at);
    }
    // An X that leaves too little for what every legal target adds can't be announced.
    let can_pay = |x| {
        if target_costs::priced(t)
            && let StackItem::Spell { card, face, .. } = entry.item
        {
            let face = t.def(card).face(face);
            return target_costs::entry_payable(s, t, entry, face, x, &mut |raise| {
                pay_at(x, raise)
            });
        }
        pay_at(x, Raise::NONE)
    };
    let beside_protection = |found| {
        if s.may_protect() && t.can(Capability::ClassProtection) {
            protected::without_protected(s, t, c.player, entry, picks, found)
        } else {
            Ok(found)
        }
    };
    if let (Some(values), Some((face, ..))) = (defined, spell) {
        return beside_protection(defined_x::options(s, t, c.player, face, values, &can_pay)?);
    }
    if t.rules_can_change_x_options()
        && let StackItem::Spell { card, face, .. } = entry.item
    {
        let face = t.def(card).face(face);
        let slot = (entry.object().expect("a spell being cast is on the stack")).slot;
        return beside_protection(x_options_under_rules(
            s,
            t,
            c,
            (slot, face),
            least,
            can_pay,
        )?);
    }
    if crate::mana::plays_from_lands(s, t, c.player) {
        let tried = least + crate::mana::X_TRIED;
        return beside_protection(x_options_with_cost_drops::<L>(least, tried, can_pay)?);
    }
    beside_protection(affordable_x_options::<L>(least, can_pay)?)
}

/// The X values of a cost paid with objects of total mana value X, as "Exile one or more other
/// artifacts you control with total mana value X" ([`Measure::TotalManaValueX`]): each total that
/// some of them come to once the mana is paid, with every target of `ability` having something
/// to choose. Where a `Large` state has more of them than one decision holds, the least ones and
/// the greatest.
#[cold]
#[inline(never)]
fn exact_total_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    ability: &Ability,
    least: u64,
    can_pay: impl Fn(u64) -> Result<bool, Full>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let entry = top(s);
    let (action, chosen) = ability
        .cost()
        .exactly_x()
        .expect("a part paid with objects of total mana value X");
    let itself = entry.object().expect("an activated ability's source").slot;
    let words = s.entry_words(entry);
    let able = parts::candidates_through(s, t, c.player, itself, action, chosen, words);
    let targets = if t.can(Capability::XTargets) {
        let source = entry.source();
        XTargets::of_ability(s, t, ability, c.player, Itself::top(entry), source, words)
    } else {
        None
    };
    let probe = rule_change::CastProbe::new();
    let mut values = Vec::new();
    for x in parts::exact_totals(s, t, able) {
        let aimed = match &targets {
            Some(targets) => targets.allows(x, &probe, &mut |_| Ok(true))?,
            None => true,
        };
        if x >= least && aimed && can_pay(x)? {
            values.push(x);
        }
    }
    if values.len() > OPTIONS {
        if std::mem::size_of::<L::Count>() == 1 {
            return Err(Full::here());
        }
        values.drain(OPTIONS - 1..values.len() - 1);
    }
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for x in values {
        out.push(Opt::Number(
            L::Count::try_from_u64(x).ok_or_else(Full::here)?,
        ))?;
    }
    Ok(out)
}

/// The X values of a cost paid with exactly X objects, as "Tap X untapped artifacts you
/// control" and "Exile X artifact cards from your graveyard", or with X counters from among
/// permanents: no more than the objects or counters ([`parts::most_x`]) that could pay once the
/// source has paid its own part and the mana is paid. A permanent tapped for mana can't be tapped
/// again (see
/// [CR 118.3](https://yawgatog.com/resources/magic-rules/#R1183)), and a card in a graveyard
/// makes no mana. Where X also counts or limits the targets of `ability`, as "Tap X untapped
/// Knights you control: Destroy target creature with power X or less" says, only a value with
/// which every target has something to choose is offered (see [CR 601.2c], which [CR 602.2b]
/// applies to an ability).
///
/// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
/// [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b
#[cold]
#[inline(never)]
fn exactly_x_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    ability: &Ability,
    least: u64,
    can_pay: impl Fn(u64) -> Result<bool, Full>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let entry = top(s);
    let cost = *ability.cost();
    let (action, chosen) = cost
        .exactly_x()
        .expect("a part paid with exactly X objects");
    let itself = entry.object().expect("an activated ability's source").slot;
    let chosen = parts::beside_source(action, chosen, cost.parts());
    let words = s.entry_words(entry);
    let able = parts::candidates_through(s, t, c.player, itself, action, &chosen, words);
    let mana = total_cost(s, t, entry, c)?;
    let kept = spent_by_entry(s, t, entry);
    let paying = mana::Paying::of_cast(s, t, entry, c);
    let full = std::cell::Cell::new(None);
    let beside = if super::color_for_life::possible(t) {
        super::owed::beside(s, t, entry, c)
    } else {
        0
    };
    let pays = |exclude| {
        super::color_for_life::payable_to_cast(s, t, c.player, mana, beside, |mana, life| {
            let paying = paying.owing(paying.owes().saturating_add(life));
            mana::payable(s, t, c.player, mana, exclude, paying)
        })
        .unwrap_or_else(|error| {
            full.set(Some(error));
            false
        })
    };
    let count = parts::most_x(s, t, able, action);
    let covers = |x: u64| -> Result<bool, Full> {
        Ok(x <= count
            && can_pay(x)?
            // X permanents to be tapped are kept back from the mana. One to be sacrificed may tap
            // for mana first, and `can_pay` refuses a mana ability that would sacrifice one of the
            // last X itself ([`super::activation_payment`]).
            && (action != CostAction::Tap
                || mana.is_zero()
                || parts::tap_beside_mana(
                    s,
                    able,
                    u16::try_from(x).map_err(|_| Full::here())?,
                    kept,
                    &pays,
                )))
    };
    let targets = if t.can(Capability::XTargets) {
        let source = entry.source();
        XTargets::of_ability(s, t, ability, c.player, Itself::top(entry), source, words)
    } else {
        None
    };
    let out = match &targets {
        Some(targets) => targeted_x_options(targets, least, false, |x, _| covers(x)),
        None => affordable_x_options::<L>(least, covers),
    }?;
    full.get().map_or(Ok(out), Err)
}

/// Find the payable prefix of each interval with the same legal targets. Keep
/// every choice that fits. When compacting, use the first and last legal X so
/// even a single legal X far from zero survives.
#[cold]
#[inline(never)]
fn targeted_x_options<L: Layout>(
    targets: &XTargets<'_, L>,
    least: u64,
    first: bool,
    pay_at: impl Fn(u64, Raise) -> Result<bool, Full>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let probe = rule_change::CastProbe::new();
    let legal = |x| targets.allows(x, &probe, &mut |raise| pay_at(x, raise));
    let starts = targets.boundaries(least);
    let stride = targets.stride();
    let mut values = Vec::new();
    let mut highest = None;
    for (i, &start) in starts.iter().enumerate() {
        if !legal(start)? {
            continue;
        }
        if first {
            values.push(start);
            break;
        }
        let end = starts.get(i + 1).map_or(MAX_X_CAP, |next| next - 1);
        let every = u64::from(stride);
        let steps = (end - start) / every;
        let max = if steps == 0 {
            start
        } else {
            start + every * find_max_x(0, |n| Ok(n <= steps && legal(start + n * every)?))?
        };
        highest = Some(max);
        let room = OPTIONS + 1 - values.len();
        values.extend((start..=max).step_by(stride.into()).take(room));
    }
    if values.len() > OPTIONS {
        if std::mem::size_of::<L::Count>() == 1 {
            return Err(Full::here());
        }
        let first = values[0];
        values.clear();
        for x in canonical_x_values(first, highest.expect("at least one legal X")) {
            if legal(x)? {
                values.push(x);
            }
        }
    }
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for x in values {
        out.push(Opt::Number(
            L::Count::try_from_u64(x).ok_or_else(Full::here)?,
        ))?;
    }
    Ok(out)
}

/// The rules that can lower costs or restrict the chosen X are read only in games with
/// cards that make such rules. The ordinary search still makes one table check.
#[cold]
#[inline(never)]
fn x_options_under_rules<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    (slot, face): (L::Slot, &Face),
    least: u64,
    can_pay: impl Fn(u64) -> Result<bool, Full>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let last_drop = SpellCosts::of(s, t, c.player)
        .last_x_cost_drop(s, t, c.player, face)
        .filter(|&last| last > least);
    // Leaving no mana over allows some values and not one between them.
    let last_drop = if crate::mana::plays_from_lands(s, t, c.player) {
        last_drop.max(Some(least + crate::mana::X_TRIED))
    } else {
        last_drop
    };
    let cast_probe = rule_change::CastProbe::new();
    let dynamic_limit = t.can(Capability::DynamicCastLimit);
    let barred = if dynamic_limit {
        rule_change::prohibited_x_values(s, t, c.player, face)
    } else {
        rule_change::BarredXs::NONE
    };
    let legal_and_payable = |x| {
        // The values between legal ones that a rule stops are taken out below: the searches need
        // the values from the last drop on to be legal up to some point. Until then, each stands
        // for the one below it.
        if dynamic_limit
            && let Some(x) = barred.allowed_up_to(x, least)
            && rule_change::prohibits_cast_at_x(s, t, c.player, (slot, face), x, &cast_probe)
        {
            return Ok(false);
        }
        can_pay(x)
    };
    let found = if let Some(last_drop) = last_drop {
        x_options_with_cost_drops::<L>(least, last_drop, legal_and_payable)?
    } else {
        affordable_x_options::<L>(least, legal_and_payable)?
    };
    if barred.is_empty() {
        return Ok(found);
    }
    without_barred::<L>(&found, &barred, least, legal_and_payable)
}

/// The X values `found` without those of `barred`, which a rule stops (see CR 601.3). Where
/// `found` leaves out some values and its greatest is barred, the greatest one below that is
/// offered in its place.
#[cold]
#[inline(never)]
fn without_barred<L: Layout>(
    found: &L::Queue<Opt<L>, OPTIONS>,
    barred: &rule_change::BarredXs,
    least: u64,
    legal: impl Fn(u64) -> Result<bool, Full>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let mut values: Vec<u64> = (found.iter())
        .filter_map(|option| {
            if let Opt::Number(x) = option {
                Some(x.to_u64())
            } else {
                None
            }
        })
        .collect();
    if let Some(&greatest) = values.last() {
        values.retain(|&x| !barred.contains(x));
        if let Some(below) = barred.allowed_up_to(greatest, least)
            && values.last().is_none_or(|&x| x < below)
            && legal(below)?
        {
            values.push(below);
        }
    }
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for x in values {
        out.push(Opt::Number(
            L::Count::try_from_u64(x).ok_or_else(Full::here)?,
        ))?;
    }
    Ok(out)
}

/// The X values `can_pay` accepts from `least`, one after another.
#[inline]
pub(crate) fn affordable_x_options<L: Layout>(
    least: u64,
    can_pay: impl Fn(u64) -> Result<bool, Full>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    let limit = least
        .saturating_add(OPTIONS as u64)
        .min(u64::from(u8::MAX) + 1);
    for x in least..limit {
        if !can_pay(x)? {
            return Ok(out);
        }
        out.push(Opt::Number(
            L::Count::try_from_u64(x).expect("bounded by layout"),
        ))?;
    }
    if !can_pay(limit)? {
        return Ok(out);
    }
    // If the next X is payable, the fixed list would hide legal values (see CR 601.2b).
    // Widen before choosing X, including when a spell divides that X among its targets.
    if std::mem::size_of::<L::Count>() == 1 {
        return Err(Full::here());
    }

    let max_x = find_max_x(limit, can_pay)?;
    let mut compact: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for x in canonical_x_values(least, max_x) {
        compact.push(Opt::Number(
            L::Count::try_from_u64(x).expect("bounded by Large::Count"),
        ))?;
    }
    Ok(compact)
}

/// Search through any possible cost decreases, then use the monotone tail.
#[cold]
#[inline(never)]
fn x_options_with_cost_drops<L: Layout>(
    least: u64,
    last_drop: u64,
    mut can_pay: impl FnMut(u64) -> Result<bool, Full>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let small = std::mem::size_of::<L::Count>() == 1;
    let end = if small {
        last_drop.min(u64::from(u8::MAX))
    } else {
        last_drop
    };
    let mut payable = Vec::new();
    for x in least..=end {
        if can_pay(x)? {
            payable.push(x);
        }
    }

    let mut max_x = payable.last().copied();
    if max_x == Some(end) {
        let cap = if small { u64::from(u8::MAX) } else { MAX_X_CAP };
        for x in end + 1..=cap.min(end + OPTIONS as u64) {
            if !can_pay(x)? {
                break;
            }
            payable.push(x);
        }
        max_x = payable.last().copied();
        if !small && max_x == Some(end + OPTIONS as u64) {
            max_x = Some(find_max_x(end + OPTIONS as u64, &mut can_pay)?);
        }
    }

    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    if let Some(max_x) = max_x {
        let first = payable[0];
        if small && payable.len() > OPTIONS {
            return Err(Full::here());
        }
        if payable.len() > OPTIONS || payable.last().copied() != Some(max_x) {
            payable = canonical_x_values(first, max_x);
            let mut legal = Vec::with_capacity(payable.len());
            for x in payable {
                if can_pay(x)? {
                    legal.push(x);
                }
            }
            payable = legal;
        }
        for x in payable {
            out.push(Opt::Number(
                L::Count::try_from_u64(x).expect("bounded by layout"),
            ))?;
        }
    }
    Ok(out)
}
