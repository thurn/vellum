//! Slow reference implementations of the engine's fast paths, which fuzzing and the scenario
//! runner check the state against at every decision (architecture §17.4). Each answers the
//! question its fast path answers from first principles, sharing as little of its code as it
//! can: a disagreement is an engine bug, never a rules outcome.
//!
//! - The layer results and the caches found with them, against a recompute from scratch.
//! - The abilities each permanent was granted, against the static abilities and effects that
//!   grant them, without the layers' table of grants ([`grants`]).
//! - Payability: the prefilter, the cached funds and the solver's plans, against a matching
//!   of each mana symbol to a unit of mana from the pool or a mana ability read off the cards.
//! - In a game whose cards have convoke or improvise, whether each such spell in a hand can be
//!   paid, against every set of the creatures or artifacts it could tap ([`objects`]).
//! - In a game whose cards have priced mana abilities or products of several terms, the cached
//!   funds and the solver's plans against every sequence of mana abilities ([`sequences`]).
//! - Agreement between priority and attacker options and the refusal queries the client uses
//!   to reject clicks ([`refusal`]).
//!
//! Implements: none. Checks optimized implementations against reference calculations.

use crate::bitboard::Bitboard;
use crate::card::{AbilityKind, ManaCost};
use crate::continuous::layers;
use crate::continuous::rule_change::SpendsToActivate;
use crate::filter::Evaluate;
use crate::fixed::Fixed;
use crate::ids::{Seat, SlotId};
use crate::invariants::{At, Violation};
use crate::layout::{Layout, Queue, Table};
use crate::mana::{self, Funds, Paying, Scan};
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::{Capability, GameTable};
use vellum_card::Monocolored;

mod combat;
mod delve;
mod grants;
mod lending;
mod limits;
mod objects;
mod outlets;
mod payment;
mod position;
mod refusal;
mod sequences;
mod snow;

pub use combat::verify_all_paths;
pub use objects::reference_pays_with_objects;
pub use outlets::{reference_outlet_outcome, reference_outlets};
use payment::{reference_payment, unrestricted_units, uses_sequences};
pub use position::position_key;
pub use sequences::reference_sequences;

fn check(ok: bool, what: &'static str, at: Option<At>) -> Result<(), Violation> {
    if ok {
        Ok(())
    } else {
        Err(Violation { what, at })
    }
}

/// Costs every check tries besides those of the cards in play: generic amounts, each kind of
/// symbol alone, the pairs a two-color deck's spells ask for, and hybrid symbols alone, beside
/// a colored symbol, and in four pairs that share a color.
const PROBES: &[ManaCost] = &[
    crate::card::mana("{W/U}{W/U}"),
    crate::card::mana("{1}{W/B}{U}"),
    crate::card::mana("{2/W}{2/U}{2/B}"),
    crate::card::mana("{1}{2/R}{2/G}{G}"),
    crate::card::mana("{G/W}{G/U}{B/G}{R/G}"),
    ManaCost::new(1, [0; 6]),
    ManaCost::new(2, [0; 6]),
    ManaCost::new(4, [0; 6]),
    ManaCost::new(0, [1, 0, 0, 0, 0, 0]),
    ManaCost::new(0, [0, 1, 0, 0, 0, 0]),
    ManaCost::new(0, [0, 0, 1, 0, 0, 0]),
    ManaCost::new(0, [0, 0, 0, 1, 0, 0]),
    ManaCost::new(0, [0, 0, 0, 0, 1, 0]),
    ManaCost::new(0, [0, 0, 0, 0, 0, 1]),
    ManaCost::new(0, [1, 1, 0, 0, 0, 0]),
    ManaCost::new(1, [2, 0, 0, 0, 0, 0]),
    ManaCost::new(1, [0, 2, 0, 0, 0, 0]),
    ManaCost::new(2, [1, 1, 0, 0, 0, 0]),
];

/// Checks the engine's fast paths against their reference implementations. It holds
/// wherever [`State::check_invariants`] does, and checks nothing once the game is over.
pub fn check_references<L: Layout>(s: &State<L>, t: &GameTable) -> Result<(), Violation> {
    if s.outcome().is_some() || s.is_derived_stale() {
        return Ok(());
    }
    check_layers(s, t)?;
    grants::check_grants(s, t)?;
    combat::check_combat(s, t)?;
    refusal::check_refusals(s, t)?;
    // A check of each player alone: the order decides only which violation is reported.
    for p in s.players().in_seat_order() {
        check_payments(s, t, p)?;
    }
    Ok(())
}

/// The layer results, the listeners, the players' rules and the knowledge the layers give,
/// against a recompute from base
/// (see [CR 613.1](https://yawgatog.com/resources/magic-rules/#R6131)):
/// "The values of an object's characteristics are determined by starting with the actual
/// object ... Then all applicable continuous effects are applied in a series of layers".
/// A chokepoint that changes a layer input without marking the results dirty leaves them
/// stale, which this sees and the dirty flag cannot.
fn check_layers<L: Layout>(s: &State<L>, t: &GameTable) -> Result<(), Violation> {
    let mut fresh = s.clone();
    fresh.forget_derived();
    // A recompute with no room for an effect stalls the game, which is then replayed in a
    // larger layout: there is no result to hold it to.
    if layers::refresh(&mut fresh, t, &mut Sink::default()).is_err() {
        return Ok(());
    }
    for ((slot, was), (_, now)) in s
        .permanents_with_derived()
        .zip(fresh.permanents_with_derived())
    {
        check(
            now == was,
            "layer results differ from a fresh recompute",
            Some(At::Slot(slot.index())),
        )?;
    }
    check(
        fresh.grant_rows() == s.grant_rows(),
        "the table of grants differs from a fresh recompute",
        None,
    )?;
    check(
        fresh.listening() == s.listening(),
        "the trigger listeners differ from a fresh recompute",
        None,
    )?;
    check(
        fresh.replacing() == s.replacing(),
        "the replacement kinds differ from a fresh recompute",
        None,
    )?;
    // The players in any order: each is checked alone.
    for player in s.players().in_seat_order() {
        check(
            fresh.rules_for(player) == s.rules_for(player),
            "the rules static abilities change differ from a fresh recompute",
            Some(At::Player(player)),
        )?;
    }
    check(
        fresh.knowledge() == s.knowledge(),
        "knowledge differs from a fresh layer recompute",
        None,
    )
}

/// Whether `player` can pay each cost of the cards they hold and control, and some
/// probes, as the prefilter, the cached funds and the solver say, against
/// [`reference_pays`].
fn check_payments<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Result<(), Violation> {
    let rich = uses_sequences(t);
    let units = if rich {
        Units::new()
    } else {
        let Some(units) = unrestricted_units(s, t, player) else {
            return Ok(());
        };
        units
    };
    let at = Some(At::Player(player));
    let hand = s.hand_by_definition(player);
    let hand = hand
        .iter()
        .filter_map(|&slot| s.card_def(t, slot))
        .flat_map(|def| def.faces.iter().map(|f| f.cost));
    let abilities = s
        .battlefield()
        .iter()
        .filter(|&&slot| s.controller(slot) == player)
        .flat_map(|&slot| {
            s.abilities(t, slot)
                .filter(|&(_, a)| a.kind() == AbilityKind::Activated)
                .map(|(_, a)| a.cost().mana)
        });
    let Ok(funds) = Funds::of(s, t, player) else {
        return Ok(());
    };
    // More sources than a small layout holds: the payment's own scan finds the layout full and
    // the game goes on in a larger one, and the funds answer yes until it does.
    let scan = Scan::of(s, t, player, Paying::NOTHING).ok();
    // With an outlet, what pays is what the brute force over outlets finds; the solver's plans
    // activate none, so they are checked against the sequences of the other mana abilities.
    // The checks of spells' restricted mana and of convoke do not count outlets yet.
    let outlets = rich && outlets::controls_outlet(s, t, player);
    // Every land in the hand costs nothing, and cards share costs: one answer checks them all.
    let mut checked: Fixed<ManaCost, 64> = Fixed::new();
    // The sequence searches try every way to pay such a cost, too many for each position.
    let probes = PROBES
        .iter()
        .copied()
        .filter(|cost| !(rich && cost.has_other_ways()));
    for cost in probes.chain(hand).chain(abilities) {
        let Some(scan) = &scan else { break };
        // X is announced before payment, as 0 here.
        let cost = ManaCost { x: 0, ..cost };
        // No payment for nothing asks what made its mana ([`snow::check_payments`]).
        if cost.snow() > 0 {
            continue;
        }
        if checked.as_slice().contains(&cost) {
            continue;
        }
        if checked.len() < 64 {
            checked.push_bounded(cost);
        }
        if outlets {
            check_outlets(s, t, player, &funds, scan, cost)?;
            continue;
        }
        if rich {
            check_sequences(s, t, player, &funds, scan, cost)?;
            continue;
        }
        let expected = reference_pays(units.as_slice(), cost);
        let none = Bitboard::EMPTY;
        let Ok(prefilter) = scan.payable(cost) else {
            continue;
        };
        check(
            prefilter == expected,
            "the payability prefilter disagrees with the reference",
            at,
        )?;
        // Mana whose restriction pays for everything but other spells counts for a payment
        // for no spell, as the reference's units count it.
        let pays = funds.pays(s, t, cost, none)
            || (mana::Paying::<L>::NOTHING.reads_restrictions(t)
                && funds.pays_restricted(s, t, cost, none, mana::Paying::NOTHING));
        check(
            pays == expected,
            "the cached funds disagree with the reference",
            at,
        )?;
        for greedy in [false, true] {
            if let Ok(plans) = scan.plans(cost, greedy) {
                check(
                    plans.is_empty() != expected,
                    "the payment solver disagrees with the reference",
                    at,
                )?;
            }
        }
    }
    if outlets {
        return Ok(());
    }
    check_spell_payments(s, t, player, &funds)?;
    check_ability_payments(s, t, player, &funds, units.as_slice())?;
    snow::check_payments(s, t, player, &funds)?;
    if t.can(Capability::PaysWithObjects) {
        objects::check_objects(s, t, player)?;
        if t.can(Capability::GraveyardMana) {
            delve::check_delve(s, t, player)?;
        }
    }
    Ok(())
}

/// Whether `player` can pay `cost` for no spell, as the cached funds and the solver's plans
/// say, against every sequence of their mana abilities ([`reference_sequences`]): in a game
/// whose cards have priced mana abilities or products of several terms, which only a payment
/// that activates them in order can use.
fn check_sequences<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    funds: &Funds<L>,
    scan: &Scan<'_, L>,
    cost: ManaCost,
) -> Result<(), Violation> {
    let Some(expected) = reference_sequences(s, t, player, cost) else {
        return Ok(());
    };
    let at = Some(At::Player(player));
    let none = Bitboard::EMPTY;
    // More sources the mana solver's classes cannot describe than a small layout holds, as
    // seventeen lands of different cards under Mana Reflection: the payment's own scan finds the
    // layout full and the game goes on in a larger one, and the funds answer yes until it does.
    let Ok(prefilter) = scan.payable(cost) else {
        return Ok(());
    };
    check(
        prefilter == expected,
        "the payability prefilter disagrees with the sequence reference",
        at,
    )?;
    check(
        funds.pays_for(s, t, cost, none, Paying::NOTHING) == expected,
        "the cached funds disagree with the sequence reference",
        at,
    )?;
    for greedy in [false, true] {
        if let Ok(plans) = scan.plans(cost, greedy) {
            check(
                plans.is_empty() != expected,
                "the payment solver disagrees with the sequence reference",
                at,
            )?;
        }
    }
    Ok(())
}

/// Whether `player` can pay `cost` for no spell, where they control an outlet: as the
/// prefilter and the cached funds say, against every sequence of their mana abilities, outlets
/// included ([`reference_outlets`]); as the solver's plans say, against every sequence of the
/// others ([`reference_sequences`]), since the solver plans no outlet.
fn check_outlets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    funds: &Funds<L>,
    scan: &Scan<'_, L>,
    cost: ManaCost,
) -> Result<(), Violation> {
    let at = Some(At::Player(player));
    let none = Bitboard::EMPTY;
    if let Some(expected) = reference_outlets(s, t, player, cost, Paying::NOTHING)
        && let Ok(prefilter) = scan.payable(cost)
    {
        check(
            prefilter == expected,
            "the payability prefilter disagrees with the outlet reference",
            at,
        )?;
        check(
            funds.pays_for(s, t, cost, none, Paying::NOTHING) == expected,
            "the cached funds disagree with the outlet reference",
            at,
        )?;
    }
    let Some(expected) = reference_sequences(s, t, player, cost) else {
        return Ok(());
    };
    if let Ok(plans) = scan.plans(cost, false) {
        check(
            plans.is_empty() != expected,
            "the payment solver disagrees with the sequence reference",
            at,
        )?;
    }
    Ok(())
}

/// Whether `player` can pay `cost` (X announced) for no spell from their pool and one tap of
/// each of their sources, as [`reference_pays`] matches it: `None` where [`unrestricted_units`]
/// cannot say the units.
pub fn reference_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost,
) -> Option<bool> {
    let units = unrestricted_units(s, t, player)?;
    Some(reference_pays(units.as_slice(), cost))
}

/// Whether `player` can pay the mana cost of each card in their hand for casting it, as the
/// prefilter, the cached funds and the solver say, against [`reference_payment`] with the
/// restricted mana that spell accepts among the units (see [CR 106.6]): "Some spells or
/// abilities that produce mana restrict how that mana can be spent". Only in a game whose
/// cards make restricted mana: in any other, a payment for a spell is one for nothing,
/// which [`check_payments`] checks.
///
/// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face a reference cast pays for"
)]
fn check_spell_payments<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    funds: &Funds<L>,
) -> Result<(), Violation> {
    if !t.can(Capability::RemembersMana) {
        return Ok(());
    }
    let at = Some(At::Player(player));
    let none = Bitboard::EMPTY;
    for &slot in s.hand_by_definition(player).iter() {
        let Some(def) = s.card_def(t, slot) else {
            continue;
        };
        for face in def.face_ixs() {
            let paying = Paying::casting(s, t, slot, face).cast_by(s, t, player);
            // X is announced before payment, as 0 here.
            let cost = ManaCost {
                x: 0,
                ..def.face(face).cost
            };
            // The units below don't say what makes them ([`snow::check_payments`]).
            if cost.snow() > 0 {
                continue;
            }
            let Some(expected) = reference_payment(s, t, player, cost, paying, none, &[]) else {
                continue;
            };
            // More sources of restricted mana than a small payment holds: the game goes on in
            // a larger layout, and the funds answer yes until it does.
            let Ok(scan) = Scan::of(s, t, player, paying) else {
                continue;
            };
            let Ok(prefilter) = scan.payable(cost) else {
                continue;
            };
            check(
                prefilter == expected,
                "the payability prefilter disagrees with the reference for a spell",
                at,
            )?;
            check(
                funds.pays_for(s, t, cost, none, paying) == expected,
                "the cached funds disagree with the reference for a spell",
                at,
            )?;
            for greedy in [false, true] {
                if let Ok(plans) = scan.plans(cost, greedy) {
                    check(
                        plans.is_empty() != expected,
                        "the payment solver disagrees with the reference for a spell",
                        at,
                    )?;
                }
            }
        }
    }
    Ok(())
}

/// Whether `player` can pay the mana cost of each activated ability on a permanent they control,
/// as the prefilter, the cached funds and the solver say, against [`reference_pays`] when a
/// spend-as-any-color rule covers the permanent, or against [`reference_sequences`] in a game
/// whose cards have priced mana abilities or change mana abilities. Only in a game whose cards
/// have such a rule: in any other, every activation's cost is unchanged and [`check_payments`]
/// checks it.
fn check_ability_payments<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    funds: &Funds<L>,
    units: &[u8],
) -> Result<(), Violation> {
    if t.rules_of(crate::state::RuleKind::SpendAsAnyColor)
        .is_empty()
        && t.rules_of(crate::state::RuleKind::SpendAsAnyColorForAnything)
            .is_empty()
    {
        return Ok(());
    }
    let at = Some(At::Player(player));
    let none = Bitboard::EMPTY;
    let rich = uses_sequences(t);
    let scan = Scan::of(s, t, player, Paying::NOTHING).ok();
    for &slot in s.battlefield() {
        if s.controller(slot) != player {
            continue;
        }
        let spends = reference_spends_to_activate(s, t, player, slot);
        check(
            crate::continuous::rule_change::spends_to_activate(s, t, player, slot) == spends,
            "what mana pays for an activation disagrees with the reference",
            at,
        )?;
        for (_, a) in s.abilities(t, slot) {
            if a.kind() != AbilityKind::Activated {
                continue;
            }
            let base = ManaCost {
                x: 0,
                ..a.cost().mana
            };
            if base.snow() > 0 {
                continue;
            }
            let ways: Vec<_> = spends.ways(spends.matched(base)).collect();
            // Priced mana abilities pay only in sequence, as for a spell above.
            let expected = if rich {
                let says = ways
                    .iter()
                    .map(|&way| reference_sequences(s, t, player, way));
                match says.collect::<Option<Vec<_>>>() {
                    Some(says) => says.contains(&true),
                    None => continue,
                }
            } else if let SpendsToActivate::FromColor(color) = spends {
                // Mana that may be of the color may be of any.
                let any = |&unit: &u8| {
                    unit | if unit >> color.index() & 1 != 0 {
                        31
                    } else {
                        0
                    }
                };
                reference_pays(&units.iter().map(any).collect::<Vec<_>>(), base)
            } else if let SpendsToActivate::ColorAs { from, to } = spends {
                // Mana that may be of the one color may be of the others.
                let too = |&unit: &u8| unit | ((unit >> from.index() & 1) * to.0);
                reference_pays(&units.iter().map(too).collect::<Vec<_>>(), base)
            } else if let SpendsToActivate::OnlyAs(color) = spends {
                // Mana of the color may be of any color, and any other mana is colorless.
                let own = 1u8 << color.index();
                let read = |&unit: &u8| {
                    (if unit & own != 0 { 31 } else { 0 }) | (if unit & !own != 0 { 32 } else { 0 })
                };
                reference_pays(&units.iter().map(read).collect::<Vec<_>>(), base)
            } else {
                reference_pays(units, ways[0])
            };
            let Some(scan) = &scan else {
                continue;
            };
            let payable = ways.iter().map(|&way| scan.payable(way));
            let Ok(prefilter) = payable.collect::<Result<Vec<_>, _>>() else {
                continue;
            };
            check(
                prefilter.contains(&true) == expected,
                "the payability prefilter disagrees with the reference for an ability",
                at,
            )?;
            // As the activation check asks, with the rich path that counts changed mana.
            let pays = |&way: &ManaCost| funds.pays_for(s, t, way, none, Paying::NOTHING);
            check(
                ways.iter().any(pays) == expected,
                "the cached funds disagree with the reference for an ability",
                at,
            )?;
            for greedy in [false, true] {
                let plans = ways.iter().map(|&way| scan.plans(way, greedy));
                if let Ok(plans) = plans.collect::<Result<Vec<_>, _>>() {
                    check(
                        plans.iter().any(|plans| !plans.is_empty()) == expected,
                        "the payment solver disagrees with the reference for an ability",
                        at,
                    )?;
                }
            }
        }
    }
    Ok(())
}

/// How resolved spells and abilities let `player` spend mana on anything: "until end of turn, you may
/// spend white mana as though it were mana of any color".
fn started_spending<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> SpendsToActivate {
    (s.rules_started_for(player).iter())
        .filter_map(|id| {
            let what = t.rule(id).what;
            if let vellum_card::Governed::SpendOnlyAs { color } = what {
                Some(SpendsToActivate::OnlyAs(color))
            } else if let vellum_card::Governed::SpendColorAsColor { from, to } = what {
                Some(SpendsToActivate::one_as(from, to))
            } else {
                matches!(what, vellum_card::Governed::SpendAsAnyColorForAnything)
                    .then_some(SpendsToActivate::AnyColor)
            }
        })
        .fold(SpendsToActivate::AsPrinted, SpendsToActivate::and)
}

/// How resolved effects and the static abilities of the permanents on the battlefield let `player` spend mana to
/// activate abilities of `source`, read directly from the permanents' abilities without
/// [`State::rules_for`]: the widest that any of them says.
fn reference_spends_to_activate<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
) -> SpendsToActivate {
    use crate::filter::Evaluate;
    let mut widest = started_spending(s, t, player);
    for &maker in s.battlefield() {
        let controller = s.controller(maker);
        let words = s.words_of(maker);
        for (_, a) in s.abilities(t, maker) {
            let Some(rule) = a.rule().filter(|_| a.kind() == AbilityKind::Static) else {
                continue;
            };
            let says = if let vellum_card::Governed::SpendOnlyAs { color } = rule.what {
                SpendsToActivate::OnlyAs(color)
            } else if let vellum_card::Governed::SpendColorAsColor { from, to } = rule.what {
                SpendsToActivate::one_as(from, to)
            } else if matches!(rule.what, vellum_card::Governed::SpendAsAnyColorForAnything)
                || source == maker
                    && matches!(
                        rule.what,
                        vellum_card::Governed::SpendAsAnyColor(vellum_card::Filter::OneOf(
                            &vellum_card::Objects::This
                        ))
                    )
                || matches!(rule.what, vellum_card::Governed::SpendAsAnyColor(filter)
                    if filter.matches(s, t, source, controller, &words))
            {
                SpendsToActivate::AnyColor
            } else if let vellum_card::Governed::SpendAnyTypeToActivate(vellum_card::Objects::This) =
                rule.what
                && source == maker
            {
                SpendsToActivate::AnyType
            } else if let vellum_card::Governed::SpendColorAsAnyColor(
                color,
                vellum_card::Objects::This,
            ) = rule.what
                && source == maker
            {
                SpendsToActivate::FromColor(color)
            } else {
                continue;
            };
            if rule.when == vellum_card::When::AsUsual
                && s.is_for(&rule.players, player, controller)
            {
                widest = widest.and(says);
            }
        }
    }
    widest
}

/// The most units of mana the reference matches: the debug builds of `next` and `apply` check
/// it (§17.4), so it allocates nothing, as the hot path does not.
const UNITS: usize = 64;

/// Units of mana, each as the set of kinds it may be.
type Units = Fixed<u8, UNITS>;

/// Whether the mana that the mana ability `ability` of the permanent in `slot` makes may be spent on
/// what `paying` is for: any mana but restricted mana, and restricted mana that its
/// restriction accepts, as read of the creature type the permanent chose
/// (see [CR 106.6](https://yawgatog.com/resources/magic-rules/#R1066)).
fn spendable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    paying: Paying<L>,
    slot: L::Slot,
    ability: (vellum_card::ObjectAbility, &crate::card::Ability),
) -> bool {
    ability.1.spend().is_none()
        || paying.reads_restrictions(t) && paying.accepts_from(s, t, slot, ability)
}

/// Whether `player` meets a mana ability's "Activate only if you control" and "Activate only
/// if" conditions, of its source in `source`
/// (see [CR 602.5](https://yawgatog.com/resources/magic-rules/#R6025)).
fn controls<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    source: L::Slot,
    a: &crate::card::Ability,
    words: &crate::card::Words,
) -> bool {
    a.only_if_you_control().is_none_or(|f| {
        s.battlefield().iter().any(|&slot: &L::Slot| {
            s.controller(slot) == player && f.matches(s, t, slot, player, words)
        })
    }) && a
        .condition()
        .is_none_or(|condition| crate::interpret::holds_for_source(s, t, source, condition, *words))
}

/// Whether a card of the game makes mana that can't pay generic mana
/// (`AlsoPays::EverythingButGeneric`), which the reference's units, each a set of kinds, cannot
/// say: the reference then has no answer, and `vellum_rules_tests`' `colored_mana` states the
/// answers.
fn limits_generic(t: &GameTable) -> bool {
    (t.restrictions().iter()).any(|r| r.also == vellum_card::AlsoPays::EverythingButGeneric)
}

/// Whether `units` pay `cost`: each colored or colorless symbol matched to a distinct unit
/// that may be its kind (augmenting paths), and enough units left for the generic part.
///
/// See [CR 601.2h](https://yawgatog.com/resources/magic-rules/#R6012h): "The player pays the total
/// cost. ... Partial payments are not allowed."
fn reference_pays(units: &[u8], cost: ManaCost) -> bool {
    if let Some(ways) = halves(cost) {
        return ways.iter().any(|&way| reference_pays(units, way));
    }
    let count = usize::try_from(cost.symbol_count()).expect("a cost's symbols fit a usize");
    if units.len() < count + usize::from(cost.generic) {
        return false;
    }
    // At most `units.len()` symbols, so they fit. A hybrid symbol is the kinds of both its
    // halves (see CR 107.4e).
    let mut symbols = Units::new();
    for (k, &n) in cost.symbols.iter().enumerate() {
        for _ in 0..n {
            symbols.push_bounded(1u8 << k);
        }
    }
    for (pair, n) in cost.hybrid.pairs() {
        for _ in 0..n {
            symbols.push_bounded(pair);
        }
    }
    let mut paying = [None; UNITS];
    for symbol in 0..symbols.len() {
        let mut seen = [false; UNITS];
        if !augment(
            symbol,
            symbols.as_slice(),
            units,
            &mut paying[..units.len()],
            &mut seen[..units.len()],
        ) {
            return false;
        }
    }
    true
}

/// `cost` with one of its monocolored hybrid symbols paid with its color and with two generic
/// mana, or one such as {C/W} with its color and with {C} (see CR 107.4e), or `None` with no such
/// symbol.
fn halves(cost: ManaCost) -> Option<[ManaCost; 2]> {
    if let Some(color) = (0..5).find(|&color| cost.hybrid.colorless_hybrid(color) > 0) {
        let mut counts = std::array::from_fn(|c| cost.hybrid.colorless_hybrid(c));
        counts[color] -= 1;
        let colored = ManaCost {
            hybrid: cost.hybrid.with_colorless_hybrid(counts),
            ..cost
        };
        let mut colorless = colored;
        colorless.symbols[color] -= 1;
        colorless.symbols[5] += 1;
        return Some([colored, colorless]);
    }
    let symbols = cost.hybrid.monocolored();
    let color = (0..5).find(|&color| symbols.count(color) > 0)?;
    let mut counts = std::array::from_fn(|c| symbols.count(c));
    counts[color] -= 1;
    let rest = ManaCost {
        hybrid: cost.hybrid.with_monocolored(Monocolored::new(counts)),
        ..cost
    };
    let (mut colored, mut generic) = (rest, rest);
    colored.symbols[color] += 1;
    generic.generic += 2;
    Some([colored, generic])
}

/// Whether either of the [`halves`] of a cost pays, by the answers for each: `None` where
/// neither says yes and one cannot say.
fn either_pays(answers: [Option<bool>; 2]) -> Option<bool> {
    if answers.contains(&Some(true)) {
        return Some(true);
    }
    let [first, second] = answers;
    Some(first? || second?)
}

/// Finds a unit for `symbol`, moving the symbols already matched to other units as needed.
fn augment(
    symbol: usize,
    symbols: &[u8],
    units: &[u8],
    paying: &mut [Option<usize>],
    seen: &mut [bool],
) -> bool {
    for u in 0..units.len() {
        if units[u] & symbols[symbol] == 0 || seen[u] {
            continue;
        }
        seen[u] = true;
        if paying[u].is_none_or(|other| augment(other, symbols, units, paying, seen)) {
            paying[u] = Some(symbol);
            return true;
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::reference_pays;
    use crate::card::{ManaCost, mana};

    const W: u8 = 1;
    const U: u8 = 2;
    const B: u8 = 4;
    const C: u8 = 1 << 5;

    #[test]
    fn the_reference_matches_symbols_to_units() {
        let wu = W | U;
        // A Tundra pays {W} or {U}, not both.
        assert!(reference_pays(&[wu], ManaCost::new(0, [1, 0, 0, 0, 0, 0])));
        assert!(!reference_pays(&[wu], ManaCost::new(0, [1, 1, 0, 0, 0, 0])));
        // Tundra and Island pay {W}{U} only with the Tundra on {W}.
        assert!(reference_pays(
            &[wu, U],
            ManaCost::new(0, [1, 1, 0, 0, 0, 0])
        ));
        // Colorless mana pays {C} and generic, never a colored symbol.
        assert!(reference_pays(
            &[C, C],
            ManaCost::new(1, [0, 0, 0, 0, 0, 1])
        ));
        assert!(!reference_pays(
            &[C, C],
            ManaCost::new(0, [0, 1, 0, 0, 0, 0])
        ));
        assert!(!reference_pays(&[U], ManaCost::new(0, [0, 0, 0, 0, 0, 1])));
        assert!(!reference_pays(
            &[U, U],
            ManaCost::new(1, [0, 2, 0, 0, 0, 0])
        ));
    }

    #[test]
    fn the_reference_pays_a_monocolored_symbol_with_its_color_or_two_mana() {
        let two = mana("{2/W}{2/U}");
        assert!(reference_pays(&[W, U], two));
        assert!(reference_pays(&[B, B, U], two));
        assert!(reference_pays(&[B, B, B, B], two));
        assert!(!reference_pays(&[B, B, B], two));
        assert!(!reference_pays(&[W, W], two));
    }

    #[test]
    fn the_reference_pays_a_hybrid_symbol_with_either_half() {
        let wb = mana("{W/B}{U}");
        assert!(reference_pays(&[W, U], wb));
        assert!(reference_pays(&[B, U], wb));
        assert!(!reference_pays(&[U, U], wb));
        // A Tundra pays {U} beside a Plains, or {W/B} beside an Island.
        assert!(reference_pays(&[W | U, W], wb));
        assert!(reference_pays(&[W | U, U], wb));
        assert!(!reference_pays(&[W | U, B | U], mana("{W/B}{W/B}{U}")));
    }
}
