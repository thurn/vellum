//! What a question asked while a spell is cast or an ability is activated is about: the cost being
//! paid, and the objects it is being paid with.
//!
//! Implements: none. Reads the cast in progress for what shows its questions.

use crate::card::{Chosen, CostAction, Purpose, Words};
use crate::decision::Decision;
use crate::layout::Layout;
use crate::state::{CastKind, CastStep, Pending, StackEntry, State};
use crate::table::{Capability, GameTable};
use vellum_kernel::layout::PaymentCost;

use super::super::steps::top;
use super::*;

/// The cost that `d` asks for where [`chosen_cost_being_paid`] knows none: what attackers owe
/// besides mana, and what another permanent adds to a spell or ability, which is asked while the
/// action runs (see CR 508.1h and CR 601.2f).
pub fn cost_asked_elsewhere<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    d: &Decision<L>,
) -> Option<(CostAction, &'static Chosen, Words)> {
    let (action, chosen) = if matches!(s.pending(), Pending::PayingPartsToAttack { .. }) {
        crate::combat::attack_parts::asked(s, t)?
    } else if d.prompt.purpose == Purpose::Sacrifice && d.filter.is_none() && !d.about.is_empty() {
        let part = crate::continuous::ability_cost_part::only_added(t)?;
        (CostAction::Sacrifice, part)
    } else {
        return None;
    };
    Some((action, chosen, Words::NONE))
}

/// The chosen-object cost the caster is paying and the words it reads through.
pub fn chosen_cost_being_paid<L: Layout>(
    s: &State<L>,
    t: &GameTable,
) -> Option<(CostAction, &'static Chosen, Words)> {
    if let Pending::Outlet {
        slot,
        ability,
        paid,
    } = s.pending()
    {
        return outlet_evidence(s, t, *slot, *ability, paid.ended);
    }
    if let Pending::ManaAction(action) = s.pending() {
        return crate::mana::tapping_x_for_mana(s, t, action);
    }
    let Pending::Casting(c) = s.pending() else {
        return None;
    };
    if let CastStep::Outlet {
        slot,
        ability,
        paid,
        ..
    } = c.step
    {
        return outlet_evidence(s, t, slot, ability, paid.ended);
    }
    let entry = top(s);
    if matches!(c.step, CastStep::Reduced) {
        if super::super::parts::paid_card::of_entry(t, entry) {
            let (action, chosen) = super::super::parts::paid_card::part(entry.ability_in(t)?)?;
            return Some((action, chosen, s.entry_words(entry)));
        }
        let (action, chosen) = super::super::x_from_cost::part_of(t, entry)?;
        return Some((action, chosen, s.entry_words(entry)));
    }
    if !matches!(c.step, CastStep::Objects(_)) {
        return None;
    }
    if !super::super::parts::pays_with_objects(s, t, entry, c) {
        return None;
    }
    let (action, chosen) = super::super::parts::part_being_paid(s, t, entry, c);
    Some((action, chosen, s.entry_words(entry)))
}

/// The part of an outlet mana ability's cost that collects evidence, while its controller chooses
/// the cards ([`crate::table::OutletCost::Evidence`]).
fn outlet_evidence<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: crate::card::ObjectAbility,
    ended: bool,
) -> Option<(CostAction, &'static Chosen, Words)> {
    if ended {
        return None;
    }
    let (_, printed) = s.abilities(t, slot).find(|&(a, _)| a == ability)?;
    let part = (printed.cost().parts().iter()).find(|part| part.evidence().is_some())?;
    let vellum_card::CostPart::Chosen(action, chosen) = part else {
        return None;
    };
    Some((*action, chosen, s.ability_words(t, slot, ability)))
}

/// The objects that the additional cost being paid has its payer choose among, as "a creature
/// you control or a warped creature card you own in exile" ([`vellum_card::CostPart::Choose`]),
/// and the words it reads through. A card chosen as X is announced
/// ([`vellum_card::CostPart::choose_exiled_x`]) comes before any part is paid and is none of them.
pub fn objects_being_chosen<L: Layout>(
    s: &State<L>,
    t: &GameTable,
) -> Option<(&'static vellum_card::Objects, Words)> {
    let (CostAction::Choose, ..) = chosen_cost_being_paid(s, t)? else {
        return None;
    };
    let Pending::Casting(c) = s.pending() else {
        return None;
    };
    if matches!(c.step, CastStep::Reduced) {
        return None;
    }
    let entry = top(s);
    Some((
        super::super::parts::chosen_among(s, t, entry, c)?,
        s.entry_words(entry),
    ))
}

/// Whether the caster is choosing the permanent for the spell's emerge cost, the creature for
/// its harmonize cost (see CR 702.180b), or a permanent to sacrifice for a lower cost. See CR 702.119c, "You choose which
/// permanent to sacrifice as you choose to pay a spell's emerge cost (see rule 601.2b), and you
/// sacrifice that permanent as you pay the total cost (see rule 601.2h)."
pub fn choosing_emerge_sacrifice<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    matches!(s.pending(), Pending::Casting(c)
        if matches!(c.step, CastStep::Reduced) && c.kind != CastKind::Activation
            && !(t.can(Capability::XTargets) && super::super::x_from_cost::of_entry(t, top(s))))
}

/// The total mana cost of the spell or ability being cast were its X announced as `x`; none
/// when nothing is being cast.
/// [CR 601.2f](https://yawgatog.com/resources/magic-rules/#R6012f): "The total cost is the
/// mana cost or alternative cost (as determined in rule 601.2b), plus all additional costs and
/// cost increases, and minus all cost reductions."
pub fn cost_being_cast<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    x: L::Count,
) -> Option<PaymentCost<L>> {
    match *s.pending() {
        Pending::Casting(mut c) => {
            if c.step == CastStep::X {
                apply_free_x(s, t, &mut c, x);
            }
            let entry = StackEntry {
                x,
                ..top(s).clone()
            };
            total_cost(s, t, &entry, &c).ok()
        }
        Pending::None
        | Pending::PlayOrDraw { .. }
        | Pending::Mulligans
        | Pending::Discard(_)
        | Pending::LegendRule { .. }
        | Pending::EnterPayingLife { .. }
        | Pending::DeclareAttackers { .. }
        | Pending::DeclareBlockers { .. }
        | Pending::CombatDamage { .. }
        | Pending::ExactCombatDamage(_)
        | Pending::Resolving(_)
        | Pending::StepActions(_)
        | Pending::TurnStart(_)
        | Pending::ReplacingLoss(_)
        | Pending::Returning(_)
        | Pending::PlayingLand { .. }
        | Pending::ApplyingLegendRule { .. }
        | Pending::TurningFaceUp { .. }
        | Pending::OrderEntered { .. }
        | Pending::EnterChoosing { .. }
        | Pending::EnterPaying { .. }
        | Pending::EnterCopying { .. }
        | Pending::ManaAction(_)
        | Pending::ManaColor { .. }
        | Pending::Outlet { .. }
        | Pending::ManaType(_)
        | Pending::ManaPrice { .. }
        | Pending::Companion { .. }
        | Pending::CommanderColor { .. }
        | Pending::ExileBeforeShuffle { .. }
        | Pending::CompanionPayment { .. }
        | Pending::CancelDelayedPayment { .. }
        | Pending::EndEffectPayment { .. }
        | Pending::UnlockingDoor { .. }
        | Pending::PlottingTop { .. }
        | Pending::PlayingUnder { .. }
        | Pending::PayingToAttack { .. }
        | Pending::PayingPartsToAttack { .. }
        | Pending::PayingPartsToBlock { .. }
        | Pending::ColorForLife(_)
        | Pending::PayingToBlock { .. }
        | Pending::AgreeToBlock { .. }
        | Pending::AgreeToAttack { .. }
        | Pending::ArrangePiles { .. }
        | Pending::CommandZone { .. }
        | Pending::Exert { .. }
        | Pending::Enlist { .. }
        | Pending::KeepTapped { .. }
        | Pending::LimitUntap { .. }
        | Pending::UntapOfType { .. }
        | Pending::ReplaceDestruction { .. }
        | Pending::ChooseSector { .. }
        | Pending::ChooseProtector { .. } => None,
    }
}

/// Whether the player casting the spell or ability in progress could pay its whole total cost
/// with what they have now, as when it was offered; false when nothing is being cast. It reads
/// the whole total cost even once part of it is paid, so after payment begins it is usually
/// false. The engine checks this only when it offers a cast, so a caller that edits a state in
/// the middle of a cast (a benchmark replacing cards with stand-ins) asks it again. A cost too
/// large to count is taken as payable.
/// [CR 118.3](https://yawgatog.com/resources/magic-rules/#R1183): "A player can't pay a cost
/// without having the necessary resources to pay it fully."
pub fn cast_payable<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    let Pending::Casting(c) = s.pending() else {
        return false;
    };
    let entry = top(s);
    let Ok(cost) = total_cost(s, t, entry, c) else {
        return true;
    };
    // What is still to be given up for a lower cost reduces it too.
    Payability::of(s, t, entry)
        .covers(s, t, c, entry, cost)
        .and_then(|pays| {
            Ok(pays
                || (t.can(Capability::UsesPermanentToCast)
                    && super::super::reduced::pays(s, t, c, entry, 0)?)
                || super::super::given_replicate::still_payable(s, t, c)?)
        })
        .unwrap_or(true)
}
