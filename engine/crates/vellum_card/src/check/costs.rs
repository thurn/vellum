//! Whether a cost has no mana, whether its parts and terms go with its mana, whether an optional
//! payment or ward can ask for it, and whether a rule change is one a definition may hold.

use super::chosen_costs::{discards, takes_several};
use super::{Checked, Malformed, Scope};
use crate::cost::{Chosen, CostAction, CostPart, Measure, Removed};
use crate::effect::{Objects, PermitStatus};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::{CastTerms, CastingKind, CastingOption, Cost, Face, ManaCost, Modification, Rider};

mod of_a_face;
use of_a_face::of_a_face;

/// Whether the restriction on the mana an instruction adds is one the engine remembers with
/// it: with no value its source chose, which a source that has left no longer has, and with no
/// rider but one that gives a spell keywords or abilities of the face ([`Rider::Gains`]). The rules
/// number the others only for a mana ability. A granted ability gives none of the face's
/// abilities, as its mana remembers the card that has the ability and not the one that grants it.
pub(super) const fn restricted_mana(scope: Scope<'_>, effect: &crate::Effect) -> Checked {
    let Some(restriction) = effect.restricted_mana() else {
        return Ok(());
    };
    if restriction.cast.chosen_values() > 0 {
        return Err(Malformed::NotYet(
            "a chosen value in the restriction of mana an instruction adds",
        ));
    }
    let (spells, modifications) = match restriction.rider {
        None => return Ok(()),
        Some(Rider::Gains {
            spells,
            modifications,
            ..
        }) => (spells, modifications),
        Some(
            Rider::Rule(_)
            | Rider::RuleFor { .. }
            | Rider::Triggers { .. }
            | Rider::WheneverCast { .. }
            | Rider::EntersWithCounters { .. }
            | Rider::EntersWithCountersBy { .. },
        ) => {
            return Err(Malformed::NotYet(
                "a rider other than what a spell gains, on mana an instruction adds",
            ));
        }
    };
    if spells.chosen_values() > 0 {
        return Err(Malformed::NotYet(
            "a chosen value in the rider of mana an instruction adds",
        ));
    }
    let mut i = 0;
    while i < modifications.len() {
        if !matches!(modifications[i], Modification::AddKeywords(_))
            && (scope.granted || !matches!(modifications[i], Modification::Grant(_)))
        {
            return Err(Malformed::NotYet(
                "mana an instruction adds that gives a spell other than keywords or the face's abilities",
            ));
        }
        if let Err(malformed) = scope.modification(&modifications[i]) {
            return Err(malformed);
        }
        i += 1;
    }
    Ok(())
}

/// Whether `filter` asks of what a cost took only its card types, supertypes, subtypes, colors,
/// whether it was multicolored, and whether it was modified or suspected, which are read from its
/// last-known information once it has left ([`Objects::Paid`]): "if the sacrificed permanent was a
/// Vehicle", "if the sacrificed creature was legendary" (see CR 608.2h).
pub(super) const fn paid_kind(filter: &Filter) -> Checked {
    if matches!(
        filter,
        Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Multicolored
            | Filter::Modified
            | Filter::Suspected
    ) {
        return Ok(());
    }
    if let Filter::Not(filter) = filter {
        return paid_kind(filter);
    }
    let (Filter::All(filters) | Filter::AnyOf(filters)) = filter else {
        return Err(Malformed::NotYet(
            "a condition on what a cost took other than its card types, supertypes, subtypes, colors, whether it was multicolored, and whether it was modified or suspected",
        ));
    };
    let mut i = 0;
    while i < filters.len() {
        if let Err(malformed) = paid_kind(&filters[i]) {
            return Err(malformed);
        }
        i += 1;
    }
    Ok(())
}

/// Whether a cost asks for no mana. [`crate::ManaCost::is_zero`] is not for a `const fn`.
pub(super) const fn no_mana(cost: &Cost) -> bool {
    let mana = &cost.mana;
    let mut symbols = 0;
    let mut i = 0;
    while i < mana.symbols.len() {
        symbols += mana.symbols[i] as u16;
        i += 1;
    }
    mana.generic == 0 && mana.x == 0 && symbols == 0 && mana.hybrid.is_empty()
}

/// Whether an [`crate::Effect::MayPay`] offers a cost the engine can ask for as it resolves
/// ([`Malformed::MayPayCost`]): mana alone, which may have {X} in it, an amount of generic mana, N life alone or with mana, an amount of life,
/// N of the payer's own counters or an amount of them, N counters of one kind from the source, collecting evidence N, foraging,
/// putting N cards opponents own from exile into their graveyards, tapping or sacrificing N
/// permanents or returning one to its owner's hand, each with no mana, sacrificing one permanent with mana, exiling N cards from the payer's
/// graveyard, alone or with mana, discarding N cards, alone or with mana, or a choice between discarding a card and paying mana
/// ([`Cost::discard_or_mana`]) or between a sacrifice and paying mana
/// ([`Cost::sacrifice_or_mana`]).
pub(super) const fn may_pay_cost(cost: &crate::Cost) -> Result<(), Malformed> {
    let no_mana = no_mana(cost);
    match cost.parts() {
        [] => Ok(()),
        [CostPart::Life(n)] if *n > 0 && cost.mana.x == 0 => Ok(()),
        [CostPart::PayCounters(_, n)] if *n > 0 && no_mana => Ok(()),
        // An amount is read as the instruction's operand is ([`crate::Effect::operands`]).
        [
            CostPart::LifeFor(_)
            | CostPart::GenericFor(_)
            | CostPart::PayCountersFor(..)
            | CostPart::This(CostAction::RemoveCounters(Some(_), Removed::Exactly(1..))),
        ] if no_mana => Ok(()),
        [part] if no_mana && matches!(part.evidence(), Some(1..)) => Ok(()),
        [part] if no_mana && (part.is_forage() || part.is_process()) => Ok(()),
        [_] if cost.discard_or_mana().is_some() || cost.sacrifice_or_mana().is_some() => Ok(()),
        [
            CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    measure: Measure::Count(1..),
                    ..
                },
            )
            | CostPart::Chosen(
                CostAction::Sacrifice,
                Chosen {
                    zone: Zone::Battlefield,
                    measure: Measure::Count(1..),
                    ..
                },
            )
            | CostPart::Chosen(
                CostAction::ReturnToHand,
                Chosen {
                    zone: Zone::Battlefield,
                    measure: Measure::Count(1),
                    ..
                },
            ),
        ] if no_mana => Ok(()),
        // Exiling cards from a graveyard or discarding cards, with mana or without, as "any
        // player may discard three cards" does, and "you may pay {1} and sacrifice an artifact".
        [
            CostPart::Chosen(
                CostAction::Exile,
                Chosen {
                    zone: Zone::Graveyard,
                    other: false,
                    measure: Measure::Count(1..),
                    ..
                },
            )
            | CostPart::Chosen(
                CostAction::Sacrifice,
                Chosen {
                    zone: Zone::Battlefield,
                    measure: Measure::Count(1),
                    ..
                },
            )
            | CostPart::Chosen(
                CostAction::Discard,
                Chosen {
                    zone: Zone::Hand,
                    other: false,
                    measure: Measure::Count(1..),
                    ..
                },
            ),
        ] if cost.mana.x == 0 => Ok(()),
        _ => Err(Malformed::MayPayCost),
    }
}

/// Whether an [`crate::Effect::MayPayAnyTimes`] offers mana alone, without {X} or Phyrexian
/// mana, and more than none, so that the asking ends ([`Malformed::MayPayCost`]).
pub(super) const fn any_times_cost(cost: &Cost) -> Result<(), Malformed> {
    if let Err(malformed) = super::snow::as_it_resolves(cost) {
        return Err(malformed);
    }
    if !cost.parts().is_empty()
        || no_mana(cost)
        || cost.mana.x > 0
        || cost.mana.hybrid.phyrexian() > 0
        || cost.mana.hybrid.phyrexian_pair().is_some()
    {
        Err(Malformed::MayPayCost)
    } else {
        Ok(())
    }
}

/// Whether an [`crate::Effect::MayPayBoundedX`] offers {X} mana: only {X} is chosen under a bound.
pub(super) const fn bounded_x_cost(cost: &ManaCost) -> Result<(), Malformed> {
    if cost.x == 0 || cost.hybrid.phyrexian() > 0 {
        Err(Malformed::MayPayCost)
    } else {
        Ok(())
    }
}

/// Whether an [`crate::Effect::MayPayUpTo`] offers mana, without {X} or Phyrexian mana, at least
/// once.
pub(super) const fn up_to_cost(cost: &ManaCost, most: u8) -> Result<(), Malformed> {
    if most == 0
        || no_mana(&Cost::mana(*cost))
        || cost.x > 0
        || cost.hybrid.phyrexian() > 0
        || cost.hybrid.phyrexian_pair().is_some()
    {
        Err(Malformed::MayPayCost)
    } else {
        Ok(())
    }
}

/// Whether `ability` is ward with a cost its effect can ask for ([`Malformed::WardCost`]).
pub(super) const fn ward_cost_ok(ability: &crate::Ability) -> bool {
    let is_ward = matches!(
        ability.trigger(),
        Some(crate::Trigger {
            event: crate::TriggerEvent::BecomesTargetOfSpellOrAbility,
            ..
        })
    );
    let cost = ability.cost();
    let no_mana = no_mana(cost);
    is_ward
        && cost.mana.x == 0
        && match cost.parts() {
            [] => !no_mana,
            [CostPart::Life(n)] => *n > 0,
            // "Ward—Get five poison counters."
            [CostPart::GetPoison(n)] => no_mana && *n > 0,
            // "Ward—Discard a card or pay {2}."
            [CostPart::OneOf(_)] => cost.discard_or_mana().is_some(),
            // "Ward—Pay life equal to Raubahn's power", or a discard.
            [
                CostPart::LifeFor(_)
                | CostPart::DiscardAtRandom(1..)
                | CostPart::Chosen(
                    CostAction::Discard,
                    Chosen {
                        zone: Zone::Hand,
                        other: false,
                        measure: Measure::Count(1),
                        ..
                    },
                ),
            ] => no_mana,
            [
                CostPart::Chosen(
                    CostAction::Sacrifice,
                    Chosen {
                        zone: Zone::Battlefield,
                        other: false,
                        measure: Measure::Count(n),
                        ..
                    },
                ),
            ] => no_mana && *n > 0,
            // "Ward—Collect evidence 4".
            [part] if matches!(part.evidence(), Some(1..)) => no_mana,
            // "Ward—Waterbend {4}".
            _ => cost.waterbends().is_some(),
        }
}

/// Whether the cost a permission has its caster pay rather than the mana cost is generic mana
/// alone, and the cast has one such cost and is not free too ([`Malformed::CastInstead`]).
pub(super) const fn cast_terms(terms: &CastTerms) -> Checked {
    // Only a permission to play the card stores how the resulting permanent enters.
    if terms.permanents_tapped && !terms.played {
        return Err(Malformed::Permitted);
    }
    // A condition is kept as the permission's status, which holds one thing.
    if terms.only_if.is_some() && !matches!(terms.status, PermitStatus::None) {
        return Err(Malformed::Permitted);
    }
    // Only an offer made as an effect resolves reads it ([`offered_terms`]).
    if terms.exiled_if.is_some() {
        return Err(Malformed::NotYet(
            "a lasting permission that exiles one kind of spell alone",
        ));
    }
    if terms.counters_for_mana_value.is_some() {
        return Err(Malformed::CastInstead);
    }
    if terms.costs_less > 0 {
        return Err(Malformed::NotYet(
            "a lasting permission to cast a spell for less",
        ));
    }
    if terms.waterbends_mana_value && (terms.free || terms.instead.is_some()) {
        return Err(Malformed::CastInstead);
    }
    if terms.pay_life_mana_value {
        if terms.free || terms.instead.is_some() || terms.waterbends_mana_value {
            return Err(Malformed::CastInstead);
        }
        // The rules ask whether life is paid of the card, before a face is chosen.
        if terms.spell.is_some() || terms.adventure_only {
            return Err(Malformed::NotYet(
                "a permission to cast one kind of spell, or an Adventure, for life",
            ));
        }
    }
    if terms.spell.is_some()
        && !terms.of_instants_and_sorceries()
        && !terms.of_creatures()
        && !terms.of_noncreatures()
        && !terms.of_three_colors()
        && terms.of_one_color().is_none()
        && !terms.of_lands()
    {
        return Err(Malformed::NotYet(
            "a lasting permission to cast one kind of spell, but for instants and sorceries, creatures, noncreatures, three colors, one color, or lands alone",
        ));
    }
    // A permission keeps one limit on the faces it allows, and an Adventure is no land.
    if terms.adventure_only && (terms.spell.is_some() || terms.played) {
        return Err(Malformed::NotYet(
            "a permission to cast a card as an Adventure that also plays lands or names a kind of spell",
        ));
    }
    if let Some(most) = terms.max_casts
        && (most == 0 || most > CastTerms::MOST_CASTS)
    {
        return Err(Malformed::NotYet(
            "a permission for no card, or for a number of cards above 15",
        ));
    }
    let Some(cost) = terms.instead else {
        return Ok(());
    };
    let colored = Cost::mana(ManaCost { generic: 0, ..cost });
    if terms.free || !no_mana(&colored) {
        return Err(Malformed::CastInstead);
    }
    Ok(())
}

/// Whether the terms of a cast offered as an effect resolves ([`crate::Effect::MayCast`]) are
/// among those an offer can say: without paying the mana cost, mana of any type, exile or the bottom
/// of a library, not both, instead of a graveyard, a lower cost, or generic mana or counters for the spell's mana value
/// rather than its mana cost, each an alternative cost and so never beside another (see CR 118.9a). The rest are of a permission
/// that lasts ([`Malformed::OfferTerms`]).
/// An offer `limited` to a mana value is of a free cast ([`Malformed::CastLimit`]).
pub(super) const fn offered_terms(terms: &CastTerms, limited: bool) -> Checked {
    if limited && !terms.free {
        return Err(Malformed::CastLimit);
    }
    // Every term is named, so that a new one is accepted or refused here on purpose.
    let CastTerms {
        free,
        counters_for_mana_value,
        any_mana: _,
        mandatory: _,
        exiled_instead,
        exiled_if,
        bottomed_instead,
        colorless_any_color,
        any_color,
        pay_life_mana_value,
        costs_more,
        costs_more_unless,
        costs_less,
        lands_tapped,
        permanents_tapped,
        played,
        later_turns,
        instead,
        waterbends_mana_value,
        during_your_turn,
        only_if,
        status,
        worded_this_turn,
        spell,
        adventure_only,
        max_casts,
    } = *terms;
    if (free && counters_for_mana_value.is_some())
        || (costs_less > 0 && terms.reduction().is_none())
        || costs_more > 0
        || costs_more_unless.is_some()
        || colorless_any_color
        || any_color
        || pay_life_mana_value
        || lands_tapped
        || permanents_tapped
        || played
        || later_turns
        || waterbends_mana_value
        || during_your_turn
        || only_if.is_some()
        || worded_this_turn
        || adventure_only
        || max_casts.is_some()
        || (exiled_instead && bottomed_instead)
        || !matches!(status, PermitStatus::None)
        || matches!(spell, Some(kind) if !of_a_face(kind) || kind.stat_values() > 1)
        || matches!(exiled_if, Some(kind) if !exiled_instead || !of_a_face(kind) || kind.stat_values() > 0)
    {
        return Err(Malformed::OfferTerms);
    }
    // One alternative cost (see CR 118.9a), of generic mana alone.
    if let Some(cost) = instead
        && (free
            || counters_for_mana_value.is_some()
            || cost.generic == 0
            || !no_mana(&Cost::mana(ManaCost { generic: 0, ..cost })))
    {
        return Err(Malformed::CastInstead);
    }
    Ok(())
}

/// [`offered_terms`] for [`crate::Effect::MayCastUpTo`], whose reader evaluates no amount for the
/// kind of spell.
pub(super) const fn offered_up_to_terms(terms: &CastTerms) -> Checked {
    if matches!(terms.spell, Some(kind) if kind.reads_amount().is_some()) {
        return Err(Malformed::OfferTerms);
    }
    offered_terms(terms, false)
}

/// Whether the engine can find the objects a [`CostPart::Choose`] names before anything
/// resolves: those of one zone, or of several.
const fn choosable(objects: &Objects) -> bool {
    if let Objects::And(one, other) = objects {
        choosable(one) && choosable(other)
    } else {
        matches!(objects, Objects::All { .. })
    }
}

/// Whether every part that pays for {X} ([`Measure::ForGenericX`]) stands beside a mana cost
/// with {X} ([`Malformed::GenericX`]), and every part that chooses names objects the engine can
/// find ([`Malformed::Choose`]).
pub(super) const fn generic_x(mana: ManaCost, parts: &[CostPart]) -> Checked {
    let mut i = 0;
    while i < parts.len() {
        match parts[i] {
            CostPart::Chosen(
                _,
                Chosen {
                    measure: Measure::ForGenericX,
                    ..
                },
            ) if mana.x == 0 => return Err(Malformed::GenericX),
            CostPart::Choose(objects) if !choosable(objects) => return Err(Malformed::Choose),
            CostPart::OneOf(costs) => {
                let mut j = 0;
                while j < costs.len() {
                    if let Err(malformed) = generic_x(costs[j].mana, costs[j].parts()) {
                        return Err(malformed);
                    }
                    j += 1;
                }
            }
            CostPart::Choose(_)
            | CostPart::This(_)
            | CostPart::Chosen(..)
            | CostPart::Loyalty(_)
            | CostPart::LoyaltyX
            | CostPart::Life(_)
            | CostPart::LifeFor(_)
            | CostPart::LifeX
            | CostPart::GenericFor(_)
            | CostPart::ManaForOthersInGraveyard(_)
            | CostPart::DiscardHand
            | CostPart::RevealHand
            | CostPart::GetPoison(_)
            | CostPart::PayCounters(..)
            | CostPart::PayCountersFor(..)
            | CostPart::PayCountersX(_)
            | CostPart::Mill(_)
            | CostPart::ExileTop(_)
            | CostPart::Materials(_)
            | CostPart::DiscardAtRandom(_)
            | CostPart::DiscardAtRandomX
            | CostPart::SpendOnlyOnX(_)
            | CostPart::ItsManaCost
            | CostPart::OpponentGainsLife(_)
            | CostPart::PaidCardManaCost
            | CostPart::GenericMana(_)
            | CostPart::Granter(_)
            | CostPart::Behold(_)
            | CostPart::BeholdAndExile(_) => {}
        }
        i += 1;
    }
    Ok(())
}

/// [`generic_x`] of the costs a face lists: its additional cost, beside its mana cost, and each
/// of its casting options that may tap for mana.
pub(super) const fn face_generic_x(face: &Face) -> Checked {
    let mut i = 0;
    while i < face.casting.len() {
        if let crate::CastingOption::Additional { cost, parts }
        | crate::CastingOption::Kicker { cost, parts, .. }
        | crate::CastingOption::Alternative { cost, parts, .. }
        | crate::CastingOption::AlternativeAsInstant { cost, parts, .. } = face.casting[i]
            && let Err(malformed) = generic_x(cost, parts)
        {
            return Err(malformed);
        }
        i += 1;
    }
    generic_x(face.cost, face.additional_cost)
}

/// Zone prohibitions need a source zone and a prohibition timing.
#[allow(clippy::too_many_lines, reason = "one arm per rule change")]
pub(super) const fn valid_rule(rule: Option<&crate::RuleChange>) -> bool {
    if let Some(rule) = rule
        && let crate::Governed::CastFromZone { zones, .. }
        | crate::Governed::PlayFromZone { zones }
        | crate::Governed::EnterFromZone { from: zones, .. } = rule.what
    {
        matches!(rule.when, crate::When::Never)
            && !zones.is_empty()
            && crate::ZoneSet::ALL.includes(zones)
    } else if let Some(rule) = rule
        && let crate::Governed::KeyedCost { keyword, cost, .. }
        | crate::Governed::GraveyardKeyed { keyword, cost, .. } = rule.what
    {
        // "Your graveyard" is the controller's own.
        let in_graveyard = matches!(rule.what, crate::Governed::GraveyardKeyed { .. });
        matches!(rule.when, crate::When::AsUsual)
            && (!in_graveyard || matches!(rule.players, crate::Players::You))
            && keyword.may_be_given(cost, in_graveyard)
    } else if let Some(rule) = rule
        && let crate::Governed::GrantWarp { cost, .. } = rule.what
    {
        // "Cards in your hand": the hand is the controller's own.
        matches!(rule.when, crate::When::AsUsual)
            && matches!(rule.players, crate::Players::You)
            && cost.x == 0
    } else if let Some(rule) = rule
        && let crate::Governed::GrantMadness(_)
        | crate::Governed::GrantRebound(_)
        | crate::Governed::GrantSplitSecond(_)
        | crate::Governed::GrantConspire(_)
        | crate::Governed::PayMoreForCounters { .. }
        | crate::Governed::GrantReplicate(_) = rule.what
    {
        // "Each card you own": its owner discards it, and is the one who may cast it. "Spells you
        // control": the player who cast the spell is the one who casts it again. "Spell you cast":
        // its caster pays for conspire or replicate, or extra mana for counters.
        matches!(rule.when, crate::When::AsUsual) && matches!(rule.players, crate::Players::You)
    } else if let Some(rule) = rule
        && let crate::Governed::GrantReplicateCost { .. }
        | crate::Governed::StationsWithPowerTimes { .. } = rule.what
    {
        says_its_number(rule)
    } else if let Some(rule) = rule
        && let crate::Governed::CastFreeOnceEachTurn { from, .. } = rule.what
    {
        // The zones a card is offered in for its own cost: a cast from a graveyard is offered apart.
        matches!(rule.when, crate::When::AsUsual)
            && matches!(rule.players, crate::Players::You)
            && !from.is_empty()
            && crate::ZoneSet::HAND
                .union(crate::ZoneSet::LIBRARY)
                .union(crate::ZoneSet::EXILE)
                .includes(from)
    } else if let Some(rule) = rule
        && let crate::Governed::CollectEvidenceInstead { evidence, .. } = rule.what
    {
        // Evidence 0 would be a free cast in other words.
        matches!(rule.when, crate::When::AsUsual) && evidence > 0
    } else if let Some(rule) = rule
        && let crate::Governed::GrantPayment { keyword, .. } = rule.what
    {
        use crate::Keywords;
        // One keyword that pays with objects as a spell is cast.
        matches!(rule.when, crate::When::AsUsual)
            && matches!(
                keyword,
                Keywords::DELVE | Keywords::CONVOKE | Keywords::IMPROVISE
            )
    } else if let Some(rule) = rule
        && let crate::Governed::LifeForMana(color) | crate::Governed::LifeForLess { color, .. } =
            rule.what
    {
        // {C} is no colored symbol, so no rule makes life pay for one (see CR 107.4f).
        matches!(rule.when, crate::When::AsUsual) && !matches!(color, crate::ManaColor::Colorless)
    } else if let Some(rule) = rule
        && let crate::Governed::ManaAbilitiesCostLife { of, life } = rule.what
    {
        matches!(rule.when, crate::When::AsUsual) && matches!(of, crate::Objects::This) && life > 0
    } else if let Some(rule) = rule
        && let crate::Governed::LoyaltyCosts(added) = rule.what
    {
        matches!(rule.when, crate::When::AsUsual) && added != 0
    } else if let Some(rule) = rule
        && let crate::Governed::ExtraLoyaltyActivations(added)
        | crate::Governed::ExtraPowerUpActivations(added) = rule.what
    {
        matches!(rule.when, crate::When::AsUsual) && added > 0
    } else if let Some(rule) = rule
        && let crate::Governed::ExtraDevotion(added) = rule.what
    {
        matches!(rule.when, crate::When::AsUsual) && added > 0
    } else if let Some(rule) = rule
        && let crate::Governed::Equip(equip) = rule.what
    {
        // Both are said of "you", the player who activates.
        matches!(rule.players, crate::Players::You)
            && matches!(
                (equip, rule.when),
                (crate::EquipRule::Timing, crate::When::AsInstant)
                    | (
                        crate::EquipRule::FirstIsFree | crate::EquipRule::FirstEachTurnIsFree,
                        crate::When::AsUsual
                    )
            )
    } else if let Some(rule) = rule
        && let crate::Governed::SpendAnyTypeToActivate(objects)
        | crate::Governed::SpendColorAsAnyColor(_, objects) = rule.what
    {
        matches!(rule.when, crate::When::AsUsual) && matches!(objects, crate::Objects::This)
    } else {
        true
    }
}

impl Scope<'_> {
    /// A cost paid as an effect resolves ([`crate::Effect::Unless`]): mana alone, an amount of life
    /// alone, generic mana for an amount alone, some of the payer's own counters or of the source's alone, a discard from hand, a sacrifice from the
    /// battlefield, tapping an untapped permanent, discarding the whole hand, or waterbending ([`Cost::waterbends`]). A
    /// sacrifice or tap takes one item accepted by its filter, and a discard one or more. Mana with {X} is the X announced for the spell or ability,
    /// so it is legal only where that has {X} in its own cost ([`Malformed::UnlessX`]).
    pub(super) const fn resolution_cost(self, cost: &Cost) -> Checked {
        if let Err(malformed) = super::snow::as_it_resolves(cost) {
            return Err(malformed);
        }
        match cost.parts() {
            [] if cost.mana.x > 0 && !self.announces_x() => Err(Malformed::UnlessX),
            [] => Ok(()),
            // The amount is read as the instruction's operand is ([`Effect::operands`]). "Unless
            // they pay X life" may be 0 (see CR 119.4b). "Unless you remove two oil counters
            // from it". "Unless you discard two cards" or "discards their hand".
            [
                CostPart::GenericFor(_)
                | CostPart::PayCountersFor(..)
                | CostPart::LifeFor(_)
                | CostPart::DiscardHand
                // "Unless you pay its mana cost": of the object with the ability.
                | CostPart::ItsManaCost
                | CostPart::This(CostAction::RemoveCounters(Some(_), Removed::Exactly(1..)))
                | CostPart::Chosen(
                    CostAction::Discard,
                    Chosen {
                        zone: Zone::Hand,
                        filter: Filter::Any,
                        other: false,
                        measure: Measure::Count(2..),
                    },
                ),
            ] if no_mana(cost) => Ok(()),
            [CostPart::Life(n) | CostPart::PayCounters(_, n)] if *n > 0 && no_mana(cost) => Ok(()),
            [
                CostPart::Chosen(
                    action,
                    Chosen {
                        zone,
                        filter,
                        other: false,
                        measure: Measure::Count(1),
                    },
                ),
            ] if no_mana(cost)
                && matches!(
                    (action, zone),
                    (CostAction::Discard, Zone::Hand)
                        | (
                            CostAction::Sacrifice
                                | CostAction::Tap
                                | CostAction::RemoveCounter(None),
                            Zone::Battlefield
                        )
                ) =>
            {
                self.filter(filter)
            }
            // "Unless they sacrifice a nonland permanent or discard a card".
            [CostPart::OneOf(alternatives)] if no_mana(cost) => self.either_cost(alternatives),
            // "Unless you waterbend {2}".
            _ if cost.waterbends().is_some() => Ok(()),
            _ => Err(Malformed::Cost),
        }
    }

    /// Whether the face lists the cost whose payment [`crate::Condition::Paid`] asks about.
    pub(super) const fn paid(self, kind: CastingKind) -> Checked {
        let casting = self.face.casting;
        let mut i = 0;
        let mut kickers = 0u8;
        while i < casting.len() {
            let paid = if matches!(casting[i], CastingOption::Kicker { .. }) {
                kickers += 1;
                Some(if kickers == 1 {
                    CastingKind::Kicker
                } else {
                    CastingKind::SecondKicker
                })
            } else {
                casting[i].kind()
            };
            if let Some(paid) = paid
                && paid.index() == kind.index()
            {
                return Ok(());
            }
            i += 1;
        }
        Err(Malformed::Paid)
    }

    /// The cost of [`crate::Effect::LoseLifeUnlessEach`]: one discard or sacrifice, or a choice
    /// between such, for each of the times, or `life` life is lost.
    pub(super) const fn cost_each_time(self, cost: &Cost, life: u8) -> Checked {
        match cost.parts() {
            [CostPart::OneOf(alternatives)] if takes_several(alternatives) => Err(Malformed::Cost),
            [
                CostPart::Chosen(
                    _,
                    Chosen {
                        measure: Measure::Count(2..),
                        ..
                    },
                )
                | CostPart::Chosen(CostAction::RemoveCounter(_), _),
            ] => Err(Malformed::Cost),
            [CostPart::Chosen(..) | CostPart::OneOf(_)] if life > 0 => self.resolution_cost(cost),
            _ => Err(Malformed::Cost),
        }
    }

    /// The cost an [`crate::Effect::MayPay`] offers ([`may_pay_cost`]), or a choice between a
    /// sacrifice and a discard.
    pub(super) const fn offered_cost(self, cost: &Cost) -> Checked {
        if let Err(malformed) = super::snow::as_it_resolves(cost) {
            return Err(malformed);
        }
        match (may_pay_cost(cost), cost.parts()) {
            (Err(_), [CostPart::OneOf(alternatives)])
                if no_mana(cost) && !takes_several(alternatives) =>
            {
                self.either_cost(alternatives)
            }
            (Ok(()), [CostPart::LifeFor(amount) | CostPart::GenericFor(amount)]) => {
                self.amount(amount)
            }
            (checked, _) => checked,
        }
    }

    /// A choice among the costs of [`CostPart::OneOf`] paid as an effect resolves: each one
    /// discard from hand or one sacrifice from the battlefield. Of an "unless", a discard may
    /// take several cards ([`takes_several`]).
    const fn either_cost(self, alternatives: &[Cost]) -> Checked {
        // A discard of several cards is the only discard among them, so that the card picked
        // first says which alternative is being paid.
        if takes_several(alternatives) && discards(alternatives) > 1 {
            return Err(Malformed::Cost);
        }
        let mut i = 0;
        while i < alternatives.len() {
            match alternatives[i].parts() {
                [
                    CostPart::Chosen(
                        CostAction::Discard,
                        Chosen {
                            zone: Zone::Hand,
                            filter,
                            other: false,
                            measure: Measure::Count(2..),
                        },
                    ),
                ] => {
                    if let Err(malformed) = self.filter(filter) {
                        return Err(malformed);
                    }
                }
                // No either/or payment takes a counter from a permanent.
                [CostPart::Chosen(CostAction::RemoveCounter(_), _)] => return Err(Malformed::Cost),
                [CostPart::Chosen(..)] => {
                    if let Err(malformed) = self.resolution_cost(&alternatives[i]) {
                        return Err(malformed);
                    }
                }
                _ => return Err(Malformed::Cost),
            }
            i += 1;
        }
        Ok(())
    }

    /// Whether {X} in a cost the ability asks for has a value: that of the {X} in the card's own
    /// mana cost or of the X in the ability's activation cost, as in "Reveal X blue cards from your
    /// hand" ([CR 107.3a]): "the controller of that spell
    /// or ability chooses and announces the value of X as part of casting the spell or activating
    /// the ability."
    ///
    /// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
    const fn announces_x(self) -> bool {
        self.face.cost.x > 0
            || self.ability.cost().mana.x > 0
            || self.ability.cost().pays_x_life()
            || self.ability.cost().pays_x_counters().is_some()
            || self.ability.cost().removes_x().is_some()
            || self.ability.cost().exactly_x().is_some()
            || crate::Cost::of_parts(self.face.additional_cost).pays_x_life()
            || crate::Cost::of_parts(self.face.additional_cost).discards_x_at_random()
            || self.ability.takes_x_from_cost()
    }
}

/// Whether a rule change with a written replicate cost, or one that has a creature station with its
/// power some number of times, is for "you" and writes a cost or a number that means something.
const fn says_its_number(rule: &crate::RuleChange) -> bool {
    if !matches!(rule.when, crate::When::AsUsual) || !matches!(rule.players, crate::Players::You) {
        return false;
    }
    if let crate::Governed::GrantReplicateCost { cost, .. } = rule.what {
        // Its caster pays it any number of times, so it is some mana, of symbols that ask for no
        // choice of their own.
        !cost.is_empty() && cost.x == 0 && cost.hybrid.phyrexian() == 0
    } else if let crate::Governed::StationsWithPowerTimes { creatures, factor } = rule.what {
        matches!(creatures, crate::Objects::This) && factor > 1
    } else {
        false
    }
}
