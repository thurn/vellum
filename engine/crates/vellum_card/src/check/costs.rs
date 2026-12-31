//! Whether a cost has no mana, whether its parts and terms go with its mana, whether an optional
//! payment or ward can ask for it.

use super::choices::choosable;
use super::chosen_costs::{discards, takes_several};
use super::{Checked, Malformed, Scope, both};
use crate::cost::{Chosen, CostAction, CostPart, Measure, Removed};
use crate::effect::PermitStatus;
use crate::filter::Filter;
use crate::ids::Zone;
use crate::{CastTerms, CastingKind, CastingOption, Cost, Face, ManaCost};

mod graveyard_top;
mod of_a_face;
mod restricted_mana;
mod valid_rule;
mod ward;
use graveyard_top::top_of_graveyard;
use of_a_face::of_a_face;
pub(super) use restricted_mana::{restricted_mana, rides_this_turn};
pub(super) use valid_rule::valid_rule;
pub(super) use ward::ward_cost_ok;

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

/// Whether an echo cost is one the engine can ask for in place of sacrificing the permanent: those
/// of [`may_pay_cost`], but for a choice between payments of mana, which only an
/// [`crate::Effect::MayPay`] offers.
pub(super) const fn echo_cost(cost: &crate::Cost) -> Result<(), Malformed> {
    if cost.mana_choice().is_some() {
        return Err(Malformed::MayPayCost);
    }
    may_pay_cost(cost)
}

/// Refuses an amount in the filter of an ability's cost, which nothing evaluates as the cost is
/// paid.
pub(super) const fn compares_no_amount(parts: &[CostPart]) -> Result<(), Malformed> {
    let mut i = 0;
    while i < parts.len() {
        if let CostPart::Chosen(_, chosen) = &parts[i]
            && let Err(malformed) = Scope::no_amount(&chosen.filter)
        {
            return Err(malformed);
        }
        i += 1;
    }
    Ok(())
}

/// Whether an [`crate::Effect::MayPay`] offers a cost the engine can ask for as it resolves
/// ([`Malformed::MayPayCost`]): mana alone, which may have {X} in it, an amount of generic mana or
/// of one color, N life alone or with mana, an amount of life,
/// N of the payer's own counters or an amount of them, N counters of one kind from the source, collecting evidence N, foraging,
/// putting N cards opponents own from exile into their graveyards, sacrificing creatures with total
/// power N, tapping or sacrificing N permanents or returning N to their owners' hands, each with no mana, sacrificing one permanent or the source with mana, exiling N cards from the payer's
/// graveyard, alone or with mana, or any number with N card types among them, discarding N cards, alone or with mana, or a choice between discarding a card and paying mana
/// ([`Cost::discard_or_mana`]), between a sacrifice and paying mana
/// ([`Cost::sacrifice_or_mana`]), between life and mana ([`Cost::life_or_mana`]) or between
/// several payments of mana ([`Cost::mana_choice`]), or sacrificing this permanent, with mana
/// or without.
pub(super) const fn may_pay_cost(cost: &crate::Cost) -> Result<(), Malformed> {
    let no_mana = no_mana(cost);
    match cost.parts() {
        [] => Ok(()),
        [CostPart::Life(n)] if *n > 0 && cost.mana.x == 0 => Ok(()),
        [CostPart::PayCounters(_, n)] if *n > 0 && no_mana => Ok(()),
        // An amount is read as the instruction's operand is ([`crate::Effect::operands`]).
        [
            CostPart::DiscardHand
            | CostPart::LifeFor(_)
            | CostPart::GenericFor(_)
            | CostPart::ManaForEach(..)
            | CostPart::PayCountersFor(..)
            | CostPart::This(CostAction::RemoveCounters(
                Some(_),
                Removed::Exactly(1..) | Removed::For(_),
            )),
        ] if no_mana => Ok(()),
        [part] if no_mana && matches!(part.evidence(), Some(1..)) => Ok(()),
        [part] if no_mana && (part.is_forage() || part.is_process()) => Ok(()),
        // "That player may pay {R}{R} or 2 life" is one of these.
        [_] if cost.discard_or_mana().is_some()
            || cost.sacrifice_or_mana().is_some()
            || cost.life_or_mana().is_some()
            || cost.mana_choice().is_some() =>
        {
            Ok(())
        }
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
                    measure: Measure::Count(1..) | Measure::TotalPower(1..),
                    ..
                },
            )
            | CostPart::Chosen(
                CostAction::ReturnToHand,
                Chosen {
                    zone: Zone::Battlefield,
                    measure: Measure::Count(1..),
                    ..
                },
            )
            // "Remove three quest counters from among permanents you control."
            | CostPart::Chosen(
                CostAction::RemoveCounter(Some(_)),
                Chosen {
                    zone: Zone::Battlefield,
                    measure: Measure::Count(1..),
                    ..
                },
            )
            // "Any number of cards from your graveyard with N or more card types among them".
            | CostPart::Chosen(
                CostAction::Exile,
                Chosen {
                    zone: Zone::Graveyard,
                    filter: crate::Filter::Any,
                    other: false,
                    measure: Measure::CardTypes(1..),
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
            )
            // "You may sacrifice this enchantment and pay {2}{G}{G}".
            | CostPart::This(CostAction::Sacrifice),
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
    // Affinity is kept as the status too, and only one change to a cost is found by the terms.
    if terms.affinity.is_some()
        && (terms.only_if.is_some()
            || !matches!(terms.status, PermitStatus::None)
            || terms.costs_more_unless.is_some())
    {
        return Err(Malformed::Permitted);
    }
    // Only offers made as an effect resolves read these two ([`offered_terms`]).
    if terms.each_card {
        return Err(Malformed::Permitted);
    }
    if terms.exiled_if.is_some() {
        return Err(Malformed::NotYet(
            "a lasting permission that exiles one kind of spell alone",
        ));
    }
    if terms.counters_for_mana_value.is_some() {
        return Err(Malformed::CastInstead);
    }
    if terms.mana_only_from_lands {
        return Err(Malformed::NotYet(
            "a lasting permission whose mana comes from lands alone",
        ));
    }
    if terms.costs_less > 0 {
        return Err(Malformed::NotYet(
            "a lasting permission to cast a spell for less",
        ));
    }
    if terms.surcharge.is_some() {
        return Err(Malformed::NotYet(
            "a lasting permission to cast a spell for more mana of a color",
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
        && !terms.of_artifacts()
        && !terms.of_permanents()
        && !terms.of_three_colors()
        && terms.of_one_color().is_none()
        && !terms.of_lands()
    {
        return Err(Malformed::NotYet(
            "a lasting permission to cast one kind of spell, but for instants and sorceries, creatures, noncreatures, artifacts, permanents, three colors, one color, or lands alone",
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
        mana_only_from_lands,
        exiled_instead,
        exiled_if,
        bottomed_instead,
        colorless_any_color,
        any_color,
        pay_life_mana_value,
        costs_more,
        costs_more_unless,
        costs_less,
        surcharge,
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
        affinity,
        each_card: _,
    } = *terms;
    if (free && (counters_for_mana_value.is_some() || pay_life_mana_value))
        || (pay_life_mana_value && counters_for_mana_value.is_some())
        || (costs_less > 0 && (terms.reduction().is_none() || surcharge.is_some()))
        || (mana_only_from_lands && (costs_less > 0 || surcharge.is_some()))
        || costs_more > 0
        || costs_more_unless.is_some()
        || colorless_any_color
        || any_color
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
        || affinity.is_some()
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
            || pay_life_mana_value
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
    // "Up to" already says how many of the cards are cast.
    if terms.each_card || matches!(terms.spell, Some(kind) if kind.reads_amount().is_some()) {
        return Err(Malformed::OfferTerms);
    }
    offered_terms(terms, false)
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
            CostPart::ExileTopOfGraveyard { count, filter } => {
                if let Err(malformed) = top_of_graveyard(count, &filter) {
                    return Err(malformed);
                }
            }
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
            | CostPart::ManaForEach(..)
            | CostPart::DiscardHand
            | CostPart::RevealHand
            | CostPart::GetPoison(_)
            | CostPart::StickerKicker
            | CostPart::PayCounters(..)
            | CostPart::PayCountersFor(..)
            | CostPart::PayCountersX(_)
            | CostPart::Mill(_)
            | CostPart::ExileTop(_)
            | CostPart::Materials(_)
            | CostPart::DiscardAtRandom(_)
            | CostPart::DiscardAtRandomX
            | CostPart::RollDie(_)
            | CostPart::SpendOnlyOnXColors(_)
            | CostPart::SpendOnlyOnX(_)
            | CostPart::ItsManaCost
            | CostPart::OpponentGainsLife(_)
            | CostPart::EachOtherPlayerGainsLife(_)
            | CostPart::TargetOpponentDraws(_)
            | CostPart::ManaCostOf(_)
            | CostPart::PaidCardManaCost
            | CostPart::GenericMana(_)
            | CostPart::Granter(_)
            | CostPart::UnattachFromSource(_)
            | CostPart::Behold(_)
            | CostPart::BeholdAndExile(_)
            | CostPart::BeholdMany { .. } => {}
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

impl Scope<'_> {
    /// A cost paid as an effect resolves ([`crate::Effect::Unless`]): mana alone, an amount of life
    /// alone, generic mana for an amount alone, counters, discarding from hand, exiling a card
    /// from the payer's graveyard, sacrificing or tapping a permanent, discarding the whole
    /// hand, milling, a choice between two amounts of mana ([`Cost::mana_choice`]), putting a
    /// card from hand on top of the library, or waterbending
    /// ([`Cost::waterbends`]). A sacrifice, tap or exile takes one item
    /// accepted by its filter, and a discard takes one or more. Mana with {X} is the X announced
    /// for the spell or ability,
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
                // "Unless you exile the top creature card of your graveyard".
                | CostPart::ExileTopOfGraveyard { .. }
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
                    (CostAction::Discard | CostAction::PutOnTop, Zone::Hand)
                        | (CostAction::Exile, Zone::Graveyard)
                        | (
                            CostAction::Sacrifice
                                | CostAction::Tap
                                | CostAction::RemoveCounter(None),
                            Zone::Battlefield
                        )
                ) =>
            {
                if matches!(zone, Zone::Battlefield) {
                    self.battlefield_filter(filter)
                } else {
                    both(Self::no_amount(filter), self.filter(filter))
                }
            }
            // "Unless they pay {B} or {3}".
            [CostPart::OneOf(_)] if cost.mana_choice().is_some() => Ok(()),
            // "Unless they sacrifice a nonland permanent or discard a card".
            [CostPart::OneOf(alternatives)] if no_mana(cost) => self.either_cost(alternatives),
            // "Unless you mill two cards".
            [CostPart::Mill(n)] if *n > 0 && no_mana(cost) => Ok(()),
            // "Unless you sacrifice N creatures, pay M life, and have target opponent draw K cards."
            [
                CostPart::Chosen(
                    CostAction::Sacrifice,
                    Chosen {
                        zone: Zone::Battlefield,
                        filter,
                        other: false,
                        measure: Measure::Count(1..),
                    },
                ),
                CostPart::Life(life),
                CostPart::TargetOpponentDraws(draw),
            ] if no_mana(cost) && *life > 0 && *draw > 0 => self.battlefield_filter(filter),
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

    /// The cost of [`crate::Effect::EachMayPay`]: a fixed amount of mana, the discard of a whole
    /// hand, or one discard or sacrifice as [`Self::cost_each_time`] allows it.
    pub(super) const fn offered_to_each(self, cost: &Cost) -> Checked {
        match cost.parts() {
            [CostPart::DiscardHand] => Ok(()),
            [] if cost.mana.x == 0 && !no_mana(cost) => Ok(()),
            _ => self.cost_each_time(cost, 1),
        }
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
                    if let Err(malformed) = both(Self::no_amount(filter), self.filter(filter)) {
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
    pub(super) const fn announces_x(self) -> bool {
        self.face.cost.x > 0
            || self.ability.cost().mana.x > 0
            || self.ability.cost().pays_x_life()
            || self.ability.cost().pays_x_counters().is_some()
            || self.ability.cost().removes_x().is_some()
            || self.ability.cost().exactly_x().is_some()
            || crate::Cost::of_parts(self.face.additional_cost).pays_x_life()
            || crate::Cost::of_parts(self.face.additional_cost).discards_x_at_random()
            || crate::Cost::of_parts(self.face.additional_cost).puts_x_counters()
            || self.ability.takes_x_from_cost()
    }
}

/// Whether `ability`, no modal one, has targets and each instance of "target" takes a fixed number
/// of permanents, as a reduction for all of them counts on
/// ([`crate::Ability::costs_less_if_all_targets`]).
pub(super) const fn takes_fixed_permanents(ability: &crate::Ability) -> bool {
    let specs = ability.targets();
    let mut i = 0;
    while i < specs.len() {
        let spec = &specs[i];
        if !matches!(spec.kind, crate::TargetKind::Permanent)
            || spec.optional
            || spec.count == 0
            || spec.up_to_x
            || spec.up_to_carried
            || spec.up_to_amount.is_some()
            || spec.exactly_x
            || spec.if_paid.is_some()
            || spec.unless_paid.is_some()
            || !matches!(spec.per, crate::target::PerPlayer::No)
        {
            return false;
        }
        i += 1;
    }
    !specs.is_empty() && ability.modes().is_none()
}
