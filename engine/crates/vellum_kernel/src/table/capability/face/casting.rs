//! The capabilities that come from a face's casting options, costs and permissions.
//!
//! Implements: none. Selects the capabilities from the game's card definitions.

use vellum_card::{Ability, CastingOption, CostAction, CostKeyword, CostPart, Face, Zone};

use super::super::body::body_capabilities;
use super::super::facts::{
    facts_read_by, facts_read_by_amount, facts_read_by_condition, facts_read_by_cost_filters,
    is_counter_payment,
};
use super::super::given_costs;
use super::super::keywords::counter_capabilities;
use super::{Capabilities, Capability};

/// A choice of costs in a face's additional cost, casting options or abilities' costs has
/// casting ask which alternative is paid, and counters a cost puts, in any of them, switch on
/// what those counters need.
fn cost_choice_capabilities(face: &Face) -> Capabilities {
    let parts = face
        .additional_cost
        .iter()
        .chain(face.casting.iter().flat_map(|option| option.parts()))
        .chain((face.abilities.iter().chain(face.grants)).flat_map(|a| a.cost().parts().iter()));
    let mut found = Capabilities::NONE;
    for part in parts {
        let alternatives = part.alternatives();
        if !alternatives.is_empty() {
            found |= Capability::CostChoices.bit();
        }
        for part in
            core::iter::once(part).chain(alternatives.iter().flat_map(vellum_card::Cost::parts))
        {
            if let CostPart::Chosen(
                CostAction::PutCounters(kind, _) | CostAction::PutXCounters(kind),
                _,
            )
            | CostPart::This(CostAction::PutCounters(kind, _)) = part
            {
                found |= counter_capabilities(*kind);
            }
        }
    }
    found
}

/// The capabilities of a way to cast that a keyword of the `CostKeyword` table names:
/// jump-start, mayhem and beam me up cast their card from a graveyard, as flashback does, and
/// sneak is offered in its caster's declare blockers step, outside the usual timing of its spell.
fn keyed_capabilities(keyword: CostKeyword) -> Capabilities {
    if keyword.zone() == Zone::Graveyard {
        Capability::GraveyardCasts.bit()
    } else if keyword.window().is_some() {
        Capability::SneakWindow.bit()
    } else {
        Capabilities::NONE
    }
}

/// What a face's own conditions on when it can be cast read: "Cast this spell only ..." and
/// "If ..., you may cast this spell as though it had flash".
fn timing_capabilities(face: &Face) -> Capabilities {
    use vellum_card::{Keywords, Modification, Objects};

    let read = |condition: Option<&vellum_card::Condition>, capability: Capability| {
        condition.map_or(Capabilities::NONE, |condition| {
            capability.bit() | facts_read_by_condition(condition)
        })
    };
    let legendary = if face.is_legendary_spell() {
        Capability::CastConditions.bit()
    } else {
        Capabilities::NONE
    };
    let mut static_flash = Capabilities::NONE;
    for layer in face.abilities.iter().filter_map(Ability::layer) {
        let adds_flash = layer.affected == Objects::This
            && layer
                .modifications
                .iter()
                .any(|m| matches!(m, Modification::AddKeywords(k) if k.contains(Keywords::FLASH)));
        if adds_flash {
            static_flash |= Capability::FlashConditions.bit()
                | layer
                    .condition
                    .as_ref()
                    .map_or(Capabilities::NONE, facts_read_by_condition);
        }
    }
    legendary
        | read(face.cast_condition, Capability::CastConditions)
        | read(face.flash_if, Capability::FlashConditions)
        | Capabilities::when(
            face.flash_if_targeting().is_some(),
            Capability::LimitsCastTargets,
        )
        | static_flash
}

/// The capabilities that come from a face's casting options, costs and permissions.
#[allow(clippy::too_many_lines)] // One exhaustive match, a line per option.
pub(super) fn casting_capabilities(face: &Face) -> Capabilities {
    let searching = face.permits_cast_while_searching();
    let mut found = Capabilities::when(searching, Capability::CastWhileSearching)
        | Capabilities::when(face.cost.snow() > 0, Capability::MarksMana)
        | Capabilities::when(
            face.x_mana().is_some()
                || face.x_colors().is_some()
                || (face.casting.iter())
                    .any(vellum_card::CastingOption::spends_one_of_each_color_on_x),
            Capability::SpendOnlyOnX,
        );
    // A payment by hand asks which colors were spent on such an X already.
    if (face.casting.iter()).any(vellum_card::CastingOption::spends_one_of_each_color_on_x) {
        found |= Capability::ColorsSpent.bit();
    }
    // A splice cost is an additional cost of the spell spliced onto (see CR 702.47a).
    let splice_parts =
        || (face.abilities.iter().filter_map(Ability::splice)).flat_map(|(_, cost)| cost.parts());
    if face
        .additional_cost
        .iter()
        .chain(face.casting.iter().flat_map(|option| option.parts()))
        .chain(splice_parts())
        .any(CostPart::requires_permanent)
    {
        found |= Capability::UsesPermanentToCast.bit();
    }
    found |= given_costs::takes_half(
        (face.additional_cost.iter())
            .chain(face.casting.iter().flat_map(|option| option.parts()))
            .chain(splice_parts()),
    );
    if face
        .additional_cost
        .iter()
        .chain(face.casting.iter().flat_map(|option| option.parts()))
        .any(is_counter_payment)
    {
        found |= Capability::PlayerCounters.bit();
    }
    // What a filter of the cost asks, as "sacrifice a creature that dealt damage this turn" does.
    for part in face
        .additional_cost
        .iter()
        .chain(face.casting.iter().flat_map(|option| option.parts()))
        .chain(splice_parts())
    {
        found |= facts_read_by_cost_filters(part);
    }
    // What the spell targets decides the evidence it asks for, and so which targets its caster can
    // pay for.
    found |= Capabilities::when(
        (face.additional_cost.iter()).any(CostPart::is_evidence_of_targets),
        Capability::PricesByTargets,
    );
    found |= Capabilities::when(
        (face.additional_cost.iter())
            .chain(face.casting.iter().flat_map(|option| option.parts()))
            .any(|part| part.evidence().is_some()),
        Capability::CollectsEvidence,
    );
    found |= Capabilities::when(
        (face.additional_cost.iter()).any(CostPart::processes),
        Capability::ProcessesExiled,
    );
    found |= timing_capabilities(face);
    found |= cost_choice_capabilities(face);
    // A spell's waterbend cost taps artifacts and creatures for generic mana, as improvise does
    // (see CR 701.67a).
    // The objects another cost exiles may be linked as those delve exiles are (see CR 607.2q).
    if face.waterbends() || face.links_exiled_cost() || face.links_beheld_card() {
        found |= Capability::PaysWithObjects.bit();
    }
    for option in face.casting {
        if option.mana_from().is_some() || option.cost().snow() > 0 {
            found |= Capability::MarksMana.bit();
        }
        if let Some(condition) = option.stated_condition() {
            found |= facts_read_by_condition(condition);
        }
        // Spectacle's and surge's conditions read the life lost and the spells cast this turn,
        // and mayhem's whether its card was discarded this turn.
        if let Some(condition) = option.cost_keyword().and_then(CostKeyword::condition) {
            found |= facts_read_by_condition(condition);
        }
    }
    // A Phyrexian symbol in the mana cost, an alternative or additional cost or an ability's
    // cost has casting ask how many of them are paid with life.
    if face.cost.phyrexian() > 0
        || face
            .casting
            .iter()
            .any(|option| option.cost().phyrexian() > 0)
        || (face.abilities.iter().chain(face.grants)).any(|a| a.cost().mana.phyrexian() > 0)
    {
        found |= Capability::Phyrexian.bit();
    }
    face.casting.iter().fold(found, |found, option| {
        found
            | match option {
                CastingOption::FromExile => {
                    Capability::CastsExiled.bit() | Capability::CastsSelfFromExile.bit()
                }
                CastingOption::Mutate { .. } => Capability::Merges.bit(),
                CastingOption::Morph(_)
                | CastingOption::Megamorph(_)
                | CastingOption::Disguise(_) => Capability::Morph.bit(),
                CastingOption::DisguiseReduced { less, .. } => {
                    Capability::Morph.bit() | facts_read_by_amount(less)
                }
                CastingOption::Escape { .. }
                | CastingOption::Flashback { .. }
                | CastingOption::FlashbackMinX { .. }
                | CastingOption::Disturb(_)
                | CastingOption::Retrace
                | CastingOption::FromGraveyardAlt { .. }
                | CastingOption::Aftermath => Capability::GraveyardCasts.bit(),
                CastingOption::FromGraveyardAltExiled { .. }
                | CastingOption::FromGraveyardExiled { .. } => {
                    Capability::GraveyardCasts.bit() | Capability::ConditionalGraveyardCasts.bit()
                }
                CastingOption::FromGraveyard {
                    enters_with,
                    only_if,
                    ..
                } => {
                    Capability::GraveyardCasts.bit()
                        | Capabilities::when(
                            only_if.is_some(),
                            Capability::ConditionalGraveyardCasts,
                        )
                        | enters_with.map_or(Capabilities::NONE, counter_capabilities)
                }
                CastingOption::Keyed { keyword, .. }
                | CastingOption::KeyedParts { keyword, .. } => keyed_capabilities(*keyword),
                // Miracle asks only of the first card a player draws each turn, so the cards
                // each player drew this turn are counted.
                CastingOption::Miracle(_) => {
                    Capability::Miracle.bit() | Capability::CardsDrawn.bit()
                }
                // Multikicker and squad are paid any number of times, counted as replicate's is.
                CastingOption::Multikicker(_)
                | CastingOption::Repeated(_)
                | CastingOption::Squad(_) => Capability::Replicate.bit(),
                CastingOption::Replicate { .. }
                | CastingOption::SquadCost(_)
                | CastingOption::RemoveCountersForReduction { .. } => {
                    Capability::Replicate.bit()
                        | Capabilities::when(
                            option.parts().iter().any(CostPart::requires_permanent),
                            Capability::UsesPermanentToCast,
                        )
                }
                CastingOption::Reduced { keyword, .. } => given_costs::reduced(*keyword),
                // A spell whose cast may sacrifice permanents chooses them as it is cast.
                CastingOption::ReducingSacrifice { .. }
                | CastingOption::OptionalSacrificeMany { .. }
                | CastingOption::ReducingExileFromHand { .. }
                | CastingOption::ReducingTap { .. } => Capability::UsesPermanentToCast.bit(),
                // The cards exiled are linked to the spell, for "a card exiled with" its permanent.
                CastingOption::ReducingExileFromGraveyard { .. } => {
                    Capability::UsesPermanentToCast.bit() | Capability::PaysWithObjects.bit()
                }
                // Madness's exile trigger, blitz's end-step sacrifice and casualty's and
                // conspire's copy are abilities the paid option supplies. The opponent promised a gift is
                // remembered as the spell becomes cast, and by the permanent it becomes.
                CastingOption::Madness(_)
                | CastingOption::MadnessPaying { .. }
                | CastingOption::Blitz { .. }
                | CastingOption::Casualty(_)
                | CastingOption::Conspire
                | CastingOption::Gift => Capability::CastResolutionTriggers.bit(),
                // X of casualty X is read from the creature its cost took.
                CastingOption::CasualtyX { .. } => {
                    Capability::CastResolutionTriggers.bit() | Capability::ReadsPaid.bit()
                }
                // Buyback reads, as the spell resolves, whether its cost was paid.
                CastingOption::Buyback(_) | CastingOption::BuybackParts { .. } => {
                    Capability::RemembersCast.bit()
                }
                // A bestowed Aura becomes unattached and stops being bestowed (see CR 702.103f).
                CastingOption::Bestow { .. } => Capability::AttachmentStateChecks.bit(),
                // A copy that no player cast is not sacrificed for the time of the cast.
                CastingOption::FlashUntilCleanup => {
                    Capability::FlashConditions.bit() | Capability::RemembersCast.bit()
                }
                // Whether its cost can be paid says whether the spell may be cast now.
                CastingOption::AdditionalForFlash { .. }
                | CastingOption::TeamworkFlash(_)
                | CastingOption::AlternativeAsInstant { .. } => Capability::FlashConditions.bit(),
                CastingOption::Assist => Capability::Assist.bit(),
                CastingOption::Foretell(_)
                | CastingOption::Bargain
                | CastingOption::Evidence(_)
                | CastingOption::Teamwork(_)
                | CastingOption::Additional { .. }
                | CastingOption::Entwine { .. }
                | CastingOption::Kicker { .. }
                | CastingOption::Offspring(_)
                | CastingOption::Impending { .. }
                | CastingOption::Awaken { .. }
                | CastingOption::Rewritten { .. }
                | CastingOption::Evoke { .. }
                | CastingOption::Alternative { .. }
                | CastingOption::AlternativeFrom { .. }
                | CastingOption::Fuse
                | CastingOption::Prototype { .. }
                | CastingOption::Dash(_)
                | CastingOption::MoreThanMeetsTheEye(_)
                | CastingOption::Warp { .. } => Capabilities::NONE,
            }
            | option.trigger().map_or(Capabilities::NONE, |(_, ability)| {
                Capability::CastResolutionTriggers.bit()
                    | body_capabilities(ability.body())
                    | facts_read_by(ability)
            })
    })
}
