//! Which choices between costs the casting steps can pay.
//!
//! Implements: none. Checks the alternatives in a card definition.

use vellum_card::Cost;

use super::{Chosen, CostAction, CostContext, CostPart, Measure, Removed, Zone, supports};

/// The activation steps choose the payment first, then ask for creatures or a
/// permanent with the named counter. Neither payment competes with a mana cost.
pub(super) fn crew_supported(cost: &Cost) -> bool {
    let Some((n, other)) = cost.crew_alternative() else {
        return false;
    };
    let [CostPart::OneOf([crew, _])] = cost.parts() else {
        return false;
    };
    *crew == Cost::crew(n)
        && cost.mana.is_zero()
        && other.mana.is_zero()
        && matches!(
            other.parts(),
            [CostPart::Chosen(
                CostAction::RemoveCounter(Some(_)),
                Chosen {
                    zone: Zone::Battlefield,
                    measure: Measure::Count(1),
                    ..
                }
            )]
        )
}

/// Whether the casting steps pay a choice among `costs`: two or more, each of mana with no X
/// and no Phyrexian symbol, and at most one part, which they pay as they pay such a part
/// alone, or which reveals one card from a spell's caster's hand. No alternative is itself a
/// choice.
pub(super) fn one_of_supported(costs: &[Cost], context: CostContext) -> bool {
    // `Casting::choose_cost` keeps the choice in four bits.
    (2..=15).contains(&costs.len())
        && costs.iter().all(|cost| {
            // "Remove a +1/+1 counter or a charge counter from a permanent you control", of a
            // named kind.
            let counter = matches!(
                cost.parts(),
                [CostPart::Chosen(
                    CostAction::RemoveCounter(Some(_)),
                    Chosen {
                        zone: Zone::Battlefield,
                        measure: Measure::Count(1),
                        ..
                    },
                )]
            );
            if counter && context == CostContext::Activation {
                return cost.mana.is_zero();
            }
            cost.mana.x == 0
                && cost.mana.phyrexian() == 0
                && match cost.parts() {
                    [] => true,
                    // A counter of any kind asks which as it is paid, which an alternative's
                    // payment never does. An untap step skips exerted permanents only in a game
                    // where a cost's own part exerts. No X is announced for an
                    // alternative. Several counters taken from among permanents, or one for a
                    // spell, are read from the cost's own part, and a permanent that granted the ability is kept from
                    // its mana only for one. Whether enough permanents will be tapped once the
                    // mana is made is asked only of the cost's own part.
                    [
                        CostPart::OneOf(_)
                        // A counted mana cost belongs to a spell's total before this choice.
                        | CostPart::ManaForOthersInGraveyard(_)
                        | CostPart::Choose(_)
                        | CostPart::BeholdAndExile(_)
                        | CostPart::BeholdMany { .. }
                        | CostPart::Granter(_)
                        | CostPart::UnattachFromSource(_)
                        | CostPart::Chosen(CostAction::RemoveCounter(_) | CostAction::RemoveCountersFromOne | CostAction::PutXCounters(_) | CostAction::Untap, _)
                        | CostPart::LifeX
                        | CostPart::PayCountersX(_)
                        | CostPart::DiscardHand
                        | CostPart::RevealHand
                        | CostPart::GetPoison(_)
                        | CostPart::This(
                            CostAction::RemoveCounter(None)
                            | CostAction::RemoveCounters(None, _)
                            | CostAction::RemoveCounters(
                                _,
                                Removed::X | Removed::AnyNumber | Removed::All,
                            )
                            | CostAction::Exert
                            | CostAction::RevealChoice,
                        ),
                    ] => false,
                    // "Reveal a Giant card from your hand or pay {2}" (see CR 701.20a), of a
                    // spell only.
                    [
                        CostPart::Chosen(
                            CostAction::Reveal,
                            Chosen {
                                zone: Zone::Hand,
                                measure: Measure::Count(1),
                                ..
                            },
                        ),
                    ] => context == CostContext::Spell,
                    [CostPart::Chosen(_, chosen)]
                        if !matches!(chosen.measure, Measure::Count(_)) =>
                    {
                        false
                    }
                    [part] => supports(part, context),
                    _ => false,
                }
        })
}

/// The second of `parts` that takes objects or counters, where one of them takes counters from
/// among permanents ([`CostPart::removes_counters_among`]), or may: such a part is paid alone.
pub(super) fn beside_counters_among<'a>(
    parts: impl Iterator<Item = &'a CostPart> + Clone,
) -> Option<&'a CostPart> {
    let among = |part: &CostPart| {
        part.removes_counters_among()
            || (part.alternatives().iter())
                .flat_map(Cost::parts)
                .any(CostPart::removes_counters_among)
    };
    if !parts.clone().any(among) {
        return None;
    }
    parts
        .filter(|part| {
            matches!(
                part,
                CostPart::Chosen(..)
                    | CostPart::OneOf(_)
                    | CostPart::This(
                        CostAction::RemoveCounter(_)
                            | CostAction::RemoveCounters(..)
                            | CostAction::PutCounters(..)
                    )
            )
        })
        .nth(1)
}
