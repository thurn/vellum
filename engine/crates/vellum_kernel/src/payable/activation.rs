//! What the engine keeps of the mana spent to activate an ability, how it pays a cost that untaps
//! chosen permanents, and when it pays one that puts its own permanent into a library.
//!
//! Implements: none. Checks whether the engine supports the costs in a card definition.

use vellum_card::cost::{Chosen, Measure};
use vellum_card::{Ability, AbilityKind, CostAction, CostPart, ManaCost, Zone, ZoneSet};

use super::Unpayable;

/// Whether the engine keeps what `a` reads of the mana spent to activate it, and pays the part of
/// its cost that untaps permanents.
pub(super) fn check(a: &Ability) -> Result<(), Unpayable> {
    if a.reads_activation_mana() && !keeps_mana(a) {
        return Err(Unpayable::Named);
    }
    if a.cost().is_paid_card_mana_cost() && !pays_for_paid_card(a) {
        return Err(Unpayable::Part(CostPart::PaidCardManaCost));
    }
    // One restriction governs all the {X} symbols of an activation (see CR 107.3a).
    let mut restricted = false;
    for part in a.cost().parts() {
        if let CostPart::SpendOnlyOnX(_) = part {
            if restricted || !a.cost().has_x_symbol() || a.kind() != AbilityKind::Activated {
                return Err(Unpayable::Part(*part));
            }
            restricted = true;
        }
    }
    one_exile_from_hand(a)?;
    one_untap(a)
}

/// Whether the part of the cost of `a` that exiles cards from its player's hand, if it has one, is
/// the only part that takes cards from there: each part is asked for by itself, so two could count
/// on the same card.
fn one_exile_from_hand(a: &Ability) -> Result<(), Unpayable> {
    let of_hand = |part: &&CostPart| {
        matches!(part, CostPart::Chosen(_, chosen) if chosen.zone == Zone::Hand)
            || matches!(part, CostPart::DiscardHand | CostPart::OneOf(_))
    };
    let parts = a.cost().parts();
    let exiles = parts.iter().any(|part| {
        matches!(part, CostPart::Chosen(CostAction::Exile, chosen) if chosen.zone == Zone::Hand)
    });
    match parts.iter().filter(of_hand).nth(1) {
        Some(part) if exiles => Err(Unpayable::Part(*part)),
        _ => Ok(()),
    }
}

/// Whether the cost of `a`, which asks for the mana cost of a card it exiles
/// ([`CostPart::PaidCardManaCost`]), exiles one card of the payer's graveyard and asks for no other
/// mana. The card is chosen before anything else about the ability, and its stack entry keeps it
/// where it would keep the permanent that granted the ability or an object that settles X.
fn pays_for_paid_card(a: &Ability) -> bool {
    let cost = a.cost();
    let beside = [CostPart::PaidCardManaCost, CostPart::TAP];
    let mut others = (cost.parts().iter()).filter(|part| !beside.contains(part));
    let one_card = matches!(
        others.next(),
        Some(CostPart::Chosen(
            CostAction::Exile,
            Chosen {
                zone: Zone::Graveyard,
                measure: Measure::Count(1),
                ..
            }
        ))
    ) && others.next().is_none();
    one_card
        && a.kind() == AbilityKind::Activated
        && cost.mana == ManaCost::NONE
        && !a.takes_x_from_cost()
        && !a.names_granter()
}

/// Whether the engine keeps the mana spent to activate `a` for its effect to read
/// ([`vellum_card::Amount::ActivationColorsSpent`],
/// [`vellum_card::Condition::ActivationSpentFrom`]). The ability's stack entry keeps it where it
/// would keep the ability's X ([`crate::state::StackEntry::activation_spent`]), so nothing else
/// about the ability may use that place, and it reads either the colors or what made the mana.
fn keeps_mana(a: &Ability) -> bool {
    let cost = a.cost();
    let mut sources = false;
    a.activation_sources(&mut |_| sources = true);
    // Each of these puts a number of its own in that place.
    let uses_x = |part: &CostPart| {
        matches!(
            part,
            CostPart::This(CostAction::RevealChoice | CostAction::RemoveCounters(..))
        ) || matches!(part, CostPart::Chosen(_, chosen)
            if matches!(chosen.measure, Measure::AtLeast(_)))
    };
    if cost.announces_x() || a.takes_x_from_cost() || cost.parts().iter().any(uses_x) {
        return false;
    }
    a.kind() == AbilityKind::Activated && !(sources && a.reads_activation_colors())
}

/// Whether the part of the cost of `a` that untaps chosen permanents, if it has one, is the only
/// part paid with chosen objects. {T} and {Q} are about the permanent with the ability. The permanents it takes may be tapped for mana first, so whether
/// it can be paid is asked after the mana, of that part alone.
fn one_untap(a: &Ability) -> Result<(), Unpayable> {
    let cost = a.cost();
    if cost.chosen_untap().is_none() {
        return Ok(());
    }
    let mut chosen = cost.parts().iter().filter(|part| {
        matches!(
            part,
            CostPart::Chosen(..)
                | CostPart::Materials(_)
                | CostPart::OneOf(_)
                | CostPart::Choose(_)
                | CostPart::Behold(_)
                | CostPart::Granter(_)
        ) || matches!(part, CostPart::This(action)
            if !matches!(action, CostAction::Tap | CostAction::Untap))
    });
    match chosen.nth(1) {
        Some(part) => Err(Unpayable::Part(*part)),
        None => Ok(()),
    }
}

/// "Equip—Pay 1 life for each card in your hand": life for an amount and nothing more, which the
/// steps of an activation keep as they do an X.
pub(super) fn is_life_for_amount(a: &Ability) -> bool {
    a.kind() == vellum_card::AbilityKind::Activated
        && a.cost().life_for().is_some()
        && a.cost().mana.is_zero()
}

/// Whether `part` of the cost of `a` is "Put this creature on the bottom of its owner's library",
/// of a permanent. Nothing else in the cost is chosen, which could take the permanent first.
pub(super) fn bottoms_itself(a: &Ability, part: &CostPart) -> bool {
    *part == CostPart::BOTTOM && a.zones() == ZoneSet::BATTLEFIELD && !a.cost().may_choose()
}

/// Whether `part` of the cost of `a` is "Unattach this Equipment", of a permanent on the
/// battlefield (see CR 701.3d).
pub(super) fn unattaches_itself(a: &Ability, part: &CostPart) -> bool {
    *part == CostPart::This(CostAction::Unattach) && a.zones() == ZoneSet::BATTLEFIELD
}

/// "Tap two untapped creatures you control that share a creature type".
pub(super) const fn taps_a_pair(part: &CostPart) -> bool {
    matches!(
        part,
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                measure: Measure::SharedCreatureType(2),
                ..
            },
        )
    )
}
