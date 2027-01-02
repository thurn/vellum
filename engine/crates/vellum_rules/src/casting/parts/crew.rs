//! Paying a part measured in total power: crew's, saddle's and teamwork's taps, and the creatures
//! a player taps past the power asked.
//!
//! Implements: none. Pays one creature toward the cost its parent module asks for.

use vellum_kernel::Number as _;
use vellum_kernel::event::{EventKind, Listens};

use super::decision::{choices, pay_with};
use super::{CastStep, Casting, OPTIONS, Opt, Pending, pay, step, top};
use crate::bitboard::Bitboard;
use crate::card::{Ability, CostAction, CostPart, Measure, Purpose, Words};
use crate::continuous::rule_change::{cant_crew, crew_power};
use crate::decision::{Candidates, DecisionKind};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::layout::Queue as _;
use crate::replacement::event::Sink;
use crate::state::{RuleKind, State};
use crate::table::{Capabilities, Capability, GameTable};

/// Taps one creature for a part measured in total power, as crewing or saddling does, and
/// returns the power still needed. The creature counts as [`crew_power`] says. See CR 702.122b: "A creature 'crews a Vehicle' when it's
/// tapped to pay the cost to activate a Vehicle's crew ability." The power left floors at 0
/// once met. A creature tapped for a spell's cost, as teamwork's is, adds its power and no more.
pub(super) fn pay_with_power<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    action: CostAction,
    slot: L::Slot,
    left: u8,
    teamwork: bool,
) -> Result<u8, Full> {
    let purpose = top(s).ability_in(t).map_or(Purpose::TapCost, purpose);
    let power = crew_power(s, t, slot, purpose);
    pay_with(s, t, sink, action, slot)?;
    if purpose == Purpose::TapCost {
        if teamwork {
            crate::stack::trigger::tapped_for_teamwork(s, t, slot)?;
        }
    } else {
        crate::stack::trigger::tapped_for_mount(s, t, slot)?;
    }
    Ok(left - u8::try_from(power.min(u64::from(left))).expect("bounded by the remaining cost"))
}

/// What a creature is tapped for by a cost of `ability` measured in total power. One of neither crew
/// nor saddle is an ordinary cost, to which a creature adds its power and no more ([`crew_power`]).
fn purpose(ability: &Ability) -> Purpose {
    if ability.is_crew() {
        Purpose::Crew
    } else if ability.saddle_value().is_some() {
        Purpose::Saddle
    } else {
        Purpose::TapCost
    }
}

/// Whether `part` is a teamwork cost's (see CR 702.194a).
fn is_teamwork(part: &CostPart) -> bool {
    (vellum_card::cost::TEAMWORK_PARTS.iter()).any(|parts| std::ptr::eq(part, &raw const parts[0]))
}

/// Those of `able`, the creatures that could pay a cost of `ability`, or of a spell with none,
/// measured in total power, that a rule change lets pay it: for a crew ability not those that can't crew Vehicles ([`cant_crew`]).
/// Saddle's cost is crew's, so the ability says which it is. For a cost of neither, a creature with
/// power below 0 is left out: it would only lower the total that the player has to reach.
#[inline]
pub(in crate::casting) fn crewers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    ability: Option<&Ability>,
    able: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    let purpose = ability.map_or(Purpose::TapCost, purpose);
    if purpose == Purpose::TapCost {
        able.filter(|slot| s.derived(slot).power.to_i64() >= 0)
    } else if purpose == Purpose::Crew && !t.rules_of(RuleKind::CantCrew).is_empty() {
        able.filter(|slot| !cant_crew(s, t, slot))
    } else {
        able
    }
}

/// Whether the creatures that can crew or saddle the permanent in `slot` have the power that its
/// crew or saddle ability asks for: what [`super::payable_through`] asks of any cost, without the
/// creatures that can't crew Vehicles, and for a saddle ability without what a creature only crews
/// with ([`vellum_card::CrewPower::PlusToCrew`], [`vellum_card::CrewPower::ToughnessToCrew`]). To
/// another cost measured in total power a creature adds its power alone.
/// Two tests while no card of the game says how a creature crews or that it can't.
#[inline]
pub(in crate::casting) fn has_crew<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &Ability,
    words: Words,
) -> bool {
    (t.rules_of(RuleKind::CantCrew).is_empty() && t.rules_of(RuleKind::CrewsWith).is_empty())
        || enough_crew(s, t, player, slot, ability, words)
}

#[cold]
#[inline(never)]
fn enough_crew<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &Ability,
    words: Words,
) -> bool {
    let purpose = purpose(ability);
    ability.cost().parts().iter().all(|part| {
        let CostPart::Chosen(action, chosen) = part else {
            return true;
        };
        let Measure::TotalPower(n) = chosen.measure else {
            return true;
        };
        let able = super::candidates_through(s, t, player, slot, *action, chosen, words);
        let able = crewers(s, t, Some(ability), able);
        super::each_able_token(s, able, slot, chosen).sum(|slot| crew_power(s, t, slot, purpose))
            >= u64::from(n)
    })
}

/// Whether a player who has tapped enough power may tap more creatures for the same crew or saddle
/// cost. The rules always allow it (see [CR 702.122a]): "Tap any number of other untapped
/// creatures you control with total power N or greater". Keep the human's crew picker open
/// even when no card counts the crew. An extra tap can leave a different set of blockers.
/// Agents also consider extra taps when a card reads the crew or the riders, or when a card in
/// the game triggers on a permanent becoming tapped. A spell's teamwork cost allows extra taps
/// too (see CR 702.194a).
///
/// [CR 702.122a]: https://yawgatog.com/resources/magic-rules/#R702122a
#[inline]
pub fn may_tap_more<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    if let Some(entry) = s.stack().last() {
        if entry.spell().is_some() {
            return t.can(Capability::WatchesTeamwork);
        }
        if s.profile()
            .taps_mana
            .contains(s.decider(entry.controller()))
            && entry.ability_in(t).is_some_and(Ability::is_crew)
        {
            return true;
        }
    }
    t.can_any(
        const {
            Capabilities::any_of([
                Capability::ReadsCrewedBy,
                Capability::ReadsCrewerKinds,
                Capability::ReadsMountedBy,
                Capability::CountsCrewPayment,
            ])
        },
    ) || t.listens_anywhere().intersects(
        const { Listens::event(EventKind::Tapped).union(Listens::event(EventKind::TappedTogether)) },
    )
}

/// Applies an answer to a crew, saddle or teamwork cost: the creature `picked` is tapped for it, and with
/// none the player taps no more. Once the power is met the cost is paid, unless the player may
/// tap another creature too ([`may_tap_more`]).
pub(super) fn perform<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    action: CostAction,
    picked: Option<L::Slot>,
) -> Result<(), Full> {
    let mut paying = step(&c);
    if let Some(slot) = picked {
        let teamwork = super::part_at(s, t, top(s), paying.part).is_some_and(is_teamwork);
        paying.left = pay_with_power(s, t, sink, action, slot, paying.left, teamwork)?;
        c.step = CastStep::Objects(paying);
        if paying.left > 0 || (may_tap_more(s, t) && !choices(s, t, top(s), &c)?.is_empty()) {
            s.ask(Pending::Casting(c));
            return Ok(());
        }
    }
    pay(s, t, sink, c, paying.part + 1)
}

/// The question of a crew, saddle or teamwork cost, with `able` the creatures the player may tap: which
/// creature, while power is still to pay, and then which one more or none. The end comes first, so
/// that a player who takes the first answer taps no more than they must.
pub(super) fn question<L: Layout>(
    able: Bitboard<L::Slot>,
    left: u8,
) -> Result<(DecisionKind, Candidates<L>), Full> {
    if left > 0 {
        return Ok((DecisionKind::ChooseObject, Candidates::Objects(able)));
    }
    let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
    options.push(Opt::Done)?;
    Candidates::<L>::extend_options(&mut options, able, |out, slot| out.push(Opt::Object(slot)))?;
    Ok((DecisionKind::ChooseUpTo, Candidates::Options(options)))
}
