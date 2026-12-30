//! What the parts of the costs a card is cast with must satisfy together.
//!
//! Implements: none. Checks whether the engine supports the costs in a card definition.

use vellum_card::{Chosen, CostAction, CostPart, Measure, Zone};

use super::Unpayable;

/// Whether `part` of `option` is the waterbend cost of an optional additional cost, "you may
/// waterbend {N}" ([`vellum_card::CastingOption::Additional`]): the option's mana is that
/// generic mana alone, and the part is its only one.
pub(super) fn optional_waterbend(option: &vellum_card::CastingOption, part: &CostPart) -> bool {
    let vellum_card::CastingOption::Additional { cost, parts } = *option else {
        return false;
    };
    let colorless = cost.symbols.iter().all(|&n| n == 0) && cost.hybrid.is_empty();
    matches!(
        parts,
        [CostPart::Chosen(CostAction::Tap, Chosen { measure: Measure::ForGeneric(n), .. })]
            if *n == cost.generic && cost.x == 0 && colorless && part.is_waterbend()
    )
}

/// Whether `part` is a morph cost's "Reveal a white card in your hand", of one card. Only the
/// special action of turning a permanent face up pays it (see CR 702.37e).
pub(super) fn turns_up_by_reveal(option: &vellum_card::CastingOption, part: &CostPart) -> bool {
    option.face_down_cast().is_some()
        && matches!(part, CostPart::Chosen(CostAction::Reveal, chosen)
            if chosen.zone == Zone::Hand && chosen.measure == Measure::Count(1))
}

/// Whether `part` is "Return X of these you control to their owner's hand", which only the casting
/// steps announce an X for ([`CostPart::return_x_to_hand`]).
pub(super) fn only_spells_pay(part: &CostPart) -> bool {
    matches!(
        part,
        CostPart::Chosen(
            CostAction::ReturnToHand,
            Chosen {
                zone: Zone::Battlefield,
                measure: Measure::ExactlyX,
                ..
            }
        )
    )
}

/// Whether `part` is "You may reveal your hand rather than pay this spell's mana cost", an
/// alternative cost that no keyword names. It takes no card, so nothing else in the cost competes
/// with it for one.
pub(super) const fn reveals_hand_instead(
    option: &vellum_card::CastingOption,
    part: &CostPart,
) -> bool {
    matches!(option, vellum_card::CastingOption::Alternative { .. })
        && matches!(part, CostPart::RevealHand)
}

/// Whether "discard your hand" ([`CostPart::DiscardHand`]), where a spell of `face` costs it, is in
/// the additional cost, once, and beside no part of any cost of the spell that takes a card from the
/// hand, returns a permanent to it or offers a choice of costs. The whole hand is discarded last, so
/// each of those would take or add one of its cards. "Sacrifice all permanents you control" beside it
/// leaves nothing to choose.
pub(super) fn whole_hand(face: &vellum_card::Face) -> Result<(), Unpayable> {
    let hand = CostPart::DiscardHand;
    let elsewhere = (face.casting.iter().map(|option| option.parts())).chain(
        (face.abilities.iter())
            .filter_map(vellum_card::Ability::splice)
            .map(|(_, cost)| cost.parts()),
    );
    let mut parts = face.additional_cost.iter().chain(elsewhere.flatten());
    let conflicts = |part: &&CostPart| {
        part.takes_from(Zone::Hand)
            || matches!(
                part,
                CostPart::OneOf(_)
                    | CostPart::DiscardHand
                    | CostPart::RevealHand
                    | CostPart::DiscardAtRandom(_)
                    | CostPart::DiscardAtRandomX
                    | CostPart::Behold(_)
                    | CostPart::BeholdAndExile(_)
                    | CostPart::BeholdMany { .. }
                    | CostPart::Chosen(CostAction::ReturnToHand | CostAction::BeamUp { .. }, _)
            )
    };
    let discards = (face.additional_cost.iter()).filter(|&&part| part == hand);
    let refused = match discards.count() {
        0 => parts.find(|&&part| part == hand),
        _ => parts.filter(conflicts).nth(1),
    };
    refused.map_or(Ok(()), |part| Err(Unpayable::Part(*part)))
}

/// Whether a part of `face` that takes the announced X of its caster's cards or
/// permanents ([`CostPart::moves_x_objects`]), or half of a kind of them, whose number the spell
/// keeps as its X ([`Measure::HalfUp`]), is the sole non-mana part paid for the spell:
/// either the whole additional cost with no option parts beside it, or the sole part of one
/// casting option when `face` has no additional cost. X is bounded by the objects that could
/// pay that part alone, so no other part may take some of them. A part that puts X counters on one
/// permanent ([`CostPart::puts_x_counters`]) is in the additional cost, not in an option or a splice cost, for which no X would be announced. Beside a half, nothing else
/// may announce an X.
pub(super) fn x_objects(face: &vellum_card::Face) -> Result<(), Unpayable> {
    let elsewhere = (face.casting.iter().map(|option| option.parts())).chain(
        (face.abilities.iter())
            .filter_map(vellum_card::Ability::splice)
            .map(|(_, cost)| cost.parts()),
    );
    if let Some(part) = elsewhere.flatten().find(|part| part.puts_x_counters()) {
        return Err(Unpayable::Part(*part));
    }
    let moves_x = |part: &&CostPart| part.moves_kept_x();
    let announced = face.cost.x > 0 || face.casting.iter().any(|option| option.cost().x > 0);
    if announced
        && let Some(half) = (face.additional_cost.iter())
            .chain(face.casting.iter().flat_map(|option| option.parts()))
            .find(|part| part.halved().is_some())
    {
        return Err(Unpayable::Part(*half));
    }
    for option in face.casting {
        if let Some(part) = option.parts().iter().find(moves_x)
            && (option.parts().len() > 1 || !face.additional_cost.is_empty())
        {
            return Err(Unpayable::Part(*part));
        }
    }
    let mut options = face.casting.iter().flat_map(|option| option.parts());
    match face.additional_cost.iter().find(moves_x) {
        Some(part) if face.additional_cost.len() > 1 || options.next().is_some() => {
            Err(Unpayable::Part(*part))
        }
        _ => Ok(()),
    }
}

/// Whether nothing else of `face` announces an X beside evidence of its targets' mana value
/// ([`Measure::TargetsManaValue`]), which the spell keeps as its X, and only its additional cost
/// asks for it, once.
pub(super) fn evidence_of_targets(face: &vellum_card::Face) -> Result<(), Unpayable> {
    let mut parts = (face.additional_cost.iter()).filter(|part| part.is_evidence_of_targets());
    let optional = (face.casting.iter())
        .flat_map(|option| option.parts())
        .find(|part| part.is_evidence_of_targets());
    let announced = face.cost.x > 0 || face.casting.iter().any(|option| option.cost().x > 0);
    match (parts.next(), parts.next(), optional) {
        (None, _, None) => Ok(()),
        (Some(_), None, None) if !announced => Ok(()),
        (Some(part), ..) | (_, _, Some(part)) => Err(Unpayable::Part(*part)),
    }
}
