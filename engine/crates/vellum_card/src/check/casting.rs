//! What the check asks of a face's casting options and the conditions on them.

use super::{Checked, Malformed, Moved, Scope, Source};
use crate::{
    Ability, AbilityKind, Amount, CastFace, CastTerms, CastingOption, Comparison, Condition, Cost,
    CostPart, Effect, Face, Filter, Objects, Players, Stat,
};

/// A face's restriction, its permission to be cast as though it had flash and its alternative
/// costs may refer only to facts available when casting begins (see CR 601.3). The
/// restriction and the permission precede all choices of costs.
pub(super) const fn conditions(face: &Face, has_source: bool) -> Checked {
    let scope = Scope {
        face,
        ability: &Ability::spell(),
        for_a_player: false,
        for_an_object: false,
        for_a_recipient: false,
        of_each_attacker: false,
        in_saved_count: false,
        by_mode_chooser: false,
        vote_options: 0,
        voted_for: crate::effect::VotedFor::Nothing,
        part: super::Part::Whole,
        granted: false,
        source: Source::of_ability(has_source),
        moved: Moved::NONE,
        those: super::Those::Other,
        nothing_ran: false,
    };
    if face.cast_condition_of_flashback
        && !(has_flashback(face.casting)
            && matches!(face.cast_condition, Some(condition) if compares_counters(condition)))
    {
        return Err(Malformed::CastCondition);
    }
    if let Some(zone) = face.cast_only_from
        && !permits_self_cast(face, zone)
    {
        return Err(Malformed::CastCondition);
    }
    let as_it_is_cast = [face.cast_condition, face.flash_if];
    let mut i = 0;
    while i < as_it_is_cast.len() {
        if let Some(condition) = as_it_is_cast[i]
            // "As though it had flash if X is 3 or less" bounds the X announced later.
            && !(i == 1 && bounds_x(face, condition))
            // "... if it targets a permanent you control" limits the target chosen later.
            && !(i == 1 && face.flash_if_targeting().is_some() && has_one_target(face))
        {
            if condition.needs_a_resolution() || condition.names_paid() {
                return Err(Malformed::CastCondition);
            }
            if let Err(error) = (Scope {
                source: Source::ProposedSpell,
                ..scope
            })
            .condition(condition)
            {
                return Err(error);
            }
        }
        i += 1;
    }
    let mut option = 0;
    while option < face.casting.len() {
        if let Some(condition) = face.casting[option].stated_condition()
            && let Err(malformed) = scope.condition(condition)
        {
            return Err(malformed);
        }
        // What reduces a disguise cost is counted with no spell or ability on the stack.
        if let CastingOption::DisguiseReduced { less, .. } = face.casting[option]
            && let Err(malformed) = scope.amount(less)
        {
            return Err(malformed);
        }
        option += 1;
    }
    Ok(())
}

impl Scope<'_> {
    /// Checks the terms of a cast offered as this ability resolves
    /// ([`super::costs::offered_terms`]), and the amount that the mana value of the spell is
    /// compared with, "a permanent spell with mana value equal to [amount]". The offer passes one
    /// number to the kind of spell, so it cannot also ask for a shared card type.
    pub(super) const fn offered(self, terms: &CastTerms, limited: bool) -> Checked {
        if let Err(malformed) = super::costs::offered_terms(terms, limited) {
            return Err(malformed);
        }
        if let Some(kind) = terms.spell
            && let Some(amount) = kind.reads_amount()
        {
            if kind.compares_names() {
                return Err(Malformed::OfferTerms);
            }
            return self.amount(amount);
        }
        Ok(())
    }
}

/// Whether `condition` says only that X is at most a number, of a face whose mana cost has an X.
/// As a flash permission it limits the X of a cast that needs it
/// ([CR 601.3b](https://yawgatog.com/resources/magic-rules/#R6013b)): "that player may consider
/// any choices to be made during that spell’s proposal that may cause that spell’s qualities to
/// change."
const fn bounds_x(face: &Face, condition: &Condition) -> bool {
    face.cost.x > 0
        && matches!(
            condition,
            Condition::Compare(Amount::X, Comparison::AtMost, Amount::Fixed(_))
        )
}

/// Whether the spell of `face` has exactly one target, so that a flash permission for some targets
/// is a limit on that one ([`Face::flash_if_targeting`]).
const fn has_one_target(face: &Face) -> bool {
    let (mut targets, mut i) = (0, 0);
    while i < face.abilities.len() {
        let ability = &face.abilities[i];
        if matches!(ability.kind(), crate::AbilityKind::Spell) {
            if ability.modes().is_some() {
                return false;
            }
            let specs = ability.targets();
            targets += specs.len();
            if specs.len() == 1 && (specs[0].count != 1 || specs[0].optional) {
                return false;
            }
        }
        i += 1;
    }
    targets == 1
}

/// Why a cost can't have its payer name a creature type.
const NAMED_TYPE: Malformed = Malformed::NotYet(
    "a creature type named for a cost by a spell that names two, is modal or chooses one for its \
     targets",
);

/// Whether a face that has its caster name a creature type to behold
/// ([`crate::CostPart::BeholdMany`]) names that one alone, since a spell keeps one chosen type, in
/// the place of its modes.
const fn names_one_type(face: &Face) -> Checked {
    let mut named = types_named(face.additional_cost);
    let mut i = 0;
    while i < face.casting.len() {
        named += types_named(face.casting[i].parts());
        i += 1;
    }
    if named == 0 {
        return Ok(());
    }
    if named > 1 {
        return Err(NAMED_TYPE);
    }
    let mut i = 0;
    while i < face.abilities.len() {
        let ability = &face.abilities[i];
        if matches!(ability.kind(), crate::ability::AbilityKind::Spell) {
            if ability.modes().is_some() {
                return Err(NAMED_TYPE);
            }
            let targets = ability.targets();
            let mut j = 0;
            while j < targets.len() {
                if targets[j].filter.chosen_values() > 0 {
                    return Err(NAMED_TYPE);
                }
                j += 1;
            }
        }
        i += 1;
    }
    Ok(())
}

/// How many of `parts` have their payer name a creature type.
const fn types_named(parts: &[crate::CostPart]) -> usize {
    let (mut named, mut i) = (0, 0);
    while i < parts.len() {
        if let Some(beheld) = parts[i].beheld()
            && beheld.choose_type
        {
            named += 1;
        }
        i += 1;
    }
    named
}

/// Whether a face's casting options are within the vocabulary's limits: at most
/// [`crate::Castings::MOST`] of them, which a cast names by a bit each, at most two
/// [`CastingOption::Kicker`] entries (`Kicker [cost1] and/or [cost2]`), megamorph only on a
/// creature card, disguise on any permanent card, and a cost paid for flash only on a face that
/// lacks it.
pub(super) const fn check_casting(face: &Face) -> Checked {
    if face.casting.len() > crate::Castings::MOST {
        return Err(Malformed::TooManyCastingOptions);
    }
    if let Err(error) = check_spell_abilities(face) {
        return Err(error);
    }
    if let Err(error) = check_teamwork(face.casting) {
        return Err(error);
    }
    if let Err(error) = names_one_type(face) {
        return Err(error);
    }
    if let Err(error) = check_counters_for_reduction(face) {
        return Err(error);
    }
    let mut kickers = 0u8;
    let (mut any_number, mut reduced) = (0u8, false);
    let mut i = 0;
    while i < face.casting.len() {
        let refused = if matches!(face.casting[i], CastingOption::Megamorph(_)) {
            !crate::Types::CREATURE.minus(face.types).is_empty()
        } else {
            matches!(
                face.casting[i],
                CastingOption::Disguise(_) | CastingOption::DisguiseReduced { .. }
            ) && (crate::Types::INSTANT.minus(face.types).is_empty()
                || crate::Types::SORCERY.minus(face.types).is_empty())
        };
        if refused {
            return Err(Malformed::FaceDownCost);
        }
        // Only generic mana is reduced (see CR 118.7a), so a cost with none has nothing to lose.
        if let CastingOption::DisguiseReduced { cost, .. } = face.casting[i]
            && cost.mana.generic == 0
        {
            return Err(Malformed::Cost);
        }
        // One cost reduced by any number of objects, of at least {1} each unless only their number
        // counts, on a mana cost, and no emerge or
        // harmonize, whose chosen object is remembered the same way.
        if let Some(crate::AnyNumber { less, .. }) = face.casting[i].any_number() {
            any_number += 1;
            let counted = matches!(face.casting[i], CastingOption::OptionalSacrificeMany { .. });
            if (less == 0) != counted || !face.has_mana_cost || any_number > 1 {
                return Err(Malformed::Cost);
            }
        }
        // Casualty X's copy has one of the first two exceptions that the face lists.
        if let CastingOption::CasualtyX { except } = face.casting[i]
            && (except.index() >= crate::cost::CASUALTY_X_COPIES.len()
                || !super::replacement::plain_exception(face, except)
                || super::replacement::keeps_colors(face, except))
        {
            return Err(Malformed::Copy);
        }
        reduced |= matches!(face.casting[i], CastingOption::Reduced { .. });
        // Offering is one sacrifice, which reduces the spell's own mana cost and adds no mana.
        if let CastingOption::Reduced {
            keyword: crate::ReducingKeyword::Offering,
            cost,
            parts,
        } = face.casting[i]
            && (!cost.is_empty()
                || !face.has_mana_cost
                || !matches!(parts, [CostPart::Chosen(crate::CostAction::Sacrifice, _)]))
        {
            return Err(Malformed::Cost);
        }
        if reduced && any_number > 0 {
            return Err(Malformed::Cost);
        }
        if misplaced_flash(face, face.casting[i]) {
            return Err(Malformed::FlashCost);
        }
        // An action a keyword names is all of its cost, so there is one, and the keyword is paid
        // rather than the mana cost and adds no parts of its own.
        if let CastingOption::KeyedParts { keyword, parts } = face.casting[i]
            && (parts.is_empty() || !keyword.parts().is_empty() || !keyword.alternative())
        {
            return Err(Malformed::Cost);
        }
        // A replicate cost is mana, or no mana and either one payment of counters or a number of
        // chosen objects: the casting steps bound how often it is paid by one of these, and
        // nothing else is paid by the time. A choice of costs could spend the same counters after the count is
        // announced, so no face has both.
        if let CastingOption::Replicate { cost, parts } = face.casting[i] {
            let free = super::costs::no_mana(&Cost::mana(cost));
            match parts {
                [] if !free => {}
                [CostPart::PayCounters(_, 1..)] if free && !has_choice(face.additional_cost) => {}
                [CostPart::Chosen(_, chosen)]
                    if free && matches!(chosen.measure, crate::Measure::Count(1..)) => {}
                _ => return Err(Malformed::Cost),
            }
        }
        if let CastingOption::SquadCost(cost) = face.casting[i]
            && let Err(err) = check_squad_cost(cost, face.additional_cost)
        {
            return Err(err);
        }
        if let CastingOption::Repeated(cost) = face.casting[i]
            && let Err(err) = check_repeated_cost(cost, face)
        {
            return Err(err);
        }
        if matches!(face.casting[i], CastingOption::Kicker { .. }) {
            kickers += 1;
            if kickers > 2 {
                return Err(Malformed::Paid);
            }
        }
        i += 1;
    }
    Ok(())
}

/// A cost lowered by counters ([`CastingOption::RemoveCountersForReduction`]) removes one counter of
/// a kind each time, and takes at least {1} off a mana cost with no {X}, since the count is
/// announced after X. It is the only cost the cast announces a number for, and no printed cost of the
/// face is lowered by a chosen object, which shares the total cost.
/// Whether a cast reaches each spell ability of a face: the one it has with no option paid
/// ([`Face::spell_ability`]), and those a casting option names ([`CastingOption::ability`]).
const fn check_spell_abilities(face: &Face) -> Checked {
    let mut unnamed = 0u8;
    let mut index = 0;
    while index < face.abilities.len() {
        if matches!(face.abilities[index].kind(), AbilityKind::Spell) {
            let mut named = false;
            let mut i = 0;
            while i < face.casting.len() {
                if let Some(ability) = face.casting[i].ability() {
                    named |= ability.index() == index;
                }
                i += 1;
            }
            if !named {
                unnamed += 1;
                if unnamed > 1 {
                    return Err(Malformed::UnreachedSpellAbility);
                }
            }
        }
        index += 1;
    }
    Ok(())
}

const fn check_counters_for_reduction(face: &Face) -> Checked {
    let (mut counted, mut others) = (0u8, false);
    let mut i = 0;
    while i < face.casting.len() {
        if let CastingOption::RemoveCountersForReduction { counter, generic } = face.casting[i] {
            counted += 1;
            if generic == 0
                || !face.has_mana_cost
                || face.cost.x > 0
                || !super::costs::no_mana(counter)
                || !matches!(
                    counter.parts(),
                    [CostPart::Chosen(
                        crate::CostAction::RemoveCounter(Some(_)),
                        crate::cost::Chosen {
                            measure: crate::Measure::Count(1),
                            ..
                        }
                    )]
                )
            {
                return Err(Malformed::Cost);
            }
        }
        others |= matches!(
            face.casting[i],
            CastingOption::Replicate { .. }
                | CastingOption::Multikicker(_)
                | CastingOption::Repeated(_)
                | CastingOption::Squad(_)
                | CastingOption::SquadCost(_)
                | CastingOption::Reduced { .. }
        ) || face.casting[i].any_number().is_some();
        i += 1;
    }
    if counted > 1 || (counted == 1 && others) {
        return Err(Malformed::Cost);
    }
    Ok(())
}

/// A nonmana squad cost has at least one part, at most one part paid with chosen objects (by a
/// positive count), and otherwise only life or player-counter payments.
const fn check_squad_cost(cost: &Cost, additional: &[CostPart]) -> Checked {
    let parts = cost.parts();
    if parts.is_empty() {
        return Err(Malformed::Cost);
    }
    let mut chosen_parts = 0u8;
    let mut p = 0;
    while p < parts.len() {
        if let CostPart::Chosen(_, chosen) = parts[p]
            && matches!(chosen.measure, crate::Measure::Count(1..))
        {
            chosen_parts += 1;
            if chosen_parts > 1 {
                return Err(Malformed::Cost);
            }
        } else if matches!(parts[p], CostPart::Life(1..))
            || (matches!(parts[p], CostPart::PayCounters(_, 1..)) && !has_choice(additional))
        {
        } else {
            return Err(Malformed::Cost);
        }
        p += 1;
    }
    Ok(())
}

/// Whether each teamwork cost of `casting` has its part ([`crate::cost::TEAMWORK_PARTS`]), and at
/// most one of its options is evidence, teamwork or a cost no keyword names, of which the kinds of
/// cost paid for a spell keep one ([`crate::CastingKinds`]).
const fn check_teamwork(casting: &[CastingOption]) -> Checked {
    let mut sharing_code = 0u8;
    let mut i = 0;
    while i < casting.len() {
        if let CastingOption::Teamwork(n) | CastingOption::TeamworkFlash(n) = casting[i]
            && (n == 0 || n as usize >= crate::cost::TEAMWORK_PARTS.len())
        {
            return Err(Malformed::Cost);
        }
        if let Some(kind) = casting[i].kind()
            && crate::CastingKinds::shares_code(kind)
        {
            sharing_code += 1;
            if sharing_code > 1 {
                return Err(Malformed::Paid);
            }
        }
        i += 1;
    }
    Ok(())
}

/// Whether `option` lets a face be cast as though it had flash when the face needs none, or asks a
/// cost for it and lists no cost ([`Malformed::FlashCost`]).
const fn misplaced_flash(face: &Face, option: CastingOption) -> bool {
    let unpaid = if let CastingOption::AdditionalForFlash { cost, parts } = option {
        parts.is_empty() && super::no_mana(&Cost::mana(cost))
    } else if matches!(
        option,
        CastingOption::AlternativeAsInstant { .. }
            | CastingOption::TeamworkFlash(_)
            | CastingOption::FlashUntilCleanup
    ) {
        false
    } else {
        return false;
    };
    unpaid
        || crate::Types::INSTANT.minus(face.types).is_empty()
        || crate::Keywords::FLASH.minus(face.keywords).is_empty()
}

/// Whether `condition` compares the counters of the player asked about, or of their opponents,
/// with a number. The kernel reads a limit on flashback for a card in a graveyard, where no
/// permanent has the condition, so it can read nothing more.
const fn compares_counters(condition: &Condition) -> bool {
    matches!(
        condition,
        Condition::Compare(
            Amount::PlayerCounters(Players::You, _)
                | Amount::Most(
                    Players::EachOpponent,
                    Amount::PlayerCounters(Players::You, _)
                ),
            _,
            Amount::Fixed(_),
        )
    )
}

/// Whether `casting` has a printed flashback cost.
const fn has_flashback(casting: &[CastingOption]) -> bool {
    let mut i = 0;
    while i < casting.len() {
        if matches!(
            casting[i],
            CastingOption::Flashback { .. } | CastingOption::FlashbackMinX { .. }
        ) {
            return true;
        }
        i += 1;
    }
    false
}

/// Whether `parts` has a choice of costs.
const fn has_choice(parts: &[CostPart]) -> bool {
    let mut i = 0;
    while i < parts.len() {
        if matches!(parts[i], CostPart::OneOf(_)) {
            return true;
        }
        i += 1;
    }
    false
}

/// Whether `effect` picks the cards it offers to cast by an upper limit on their mana value. It is read of
/// the spell that would be cast (see CR 601.3e), which a card's other face need not pass, so it
/// goes in [`CastTerms::spell`] or `free_below`. A target is chosen as a card, so a target's
/// filter may still read it.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "nothing else picks cards by a filter or compares a stat"
)]
pub(super) const fn limits_cards_by_mana_value(effect: &Effect) -> bool {
    match effect {
        Effect::MayCast { card, .. } => picked_by_mana_value(card),
        Effect::MayCastUpTo { cards, .. } => picked_by_mana_value(cards),
        _ => false,
    }
}

#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "nothing else picks cards by a filter or compares a stat"
)]
const fn picked_by_mana_value(cards: &Objects) -> bool {
    match cards {
        Objects::InZoneOf { filter, .. } => reads_mana_value(filter),
        Objects::Matching(among, filter) => reads_mana_value(filter) || picked_by_mana_value(among),
        Objects::And(one, other) => picked_by_mana_value(one) || picked_by_mana_value(other),
        _ => false,
    }
}

#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "nothing else picks cards by a filter or compares a stat"
)]
const fn reads_mana_value(filter: &Filter) -> bool {
    match filter {
        Filter::Stat { stat, cmp, .. } => {
            matches!(stat, Stat::ManaValue)
                && matches!(cmp, Comparison::AtMost | Comparison::LessThan)
        }
        Filter::Not(inner) => reads_mana_value(inner),
        Filter::All(filters) | Filter::AnyOf(filters) => {
            let mut i = 0;
            while i < filters.len() {
                if reads_mana_value(&filters[i]) {
                    return true;
                }
                i += 1;
            }
            false
        }
        _ => false,
    }
}

/// Whether `effect` offers a cast for a substitute for its mana cost together with something the
/// substitute rules out. The substitute is the one alternative cost of the cast (see
/// CR 118.9a), and only a cast face up pays it.
pub(super) const fn substitute_conflicts(effect: &Effect) -> bool {
    let Effect::MayCast {
        instead: Some(_),
        terms,
        free_below,
        face,
        within_x,
        any_number,
        ..
    } = effect
    else {
        return false;
    };
    terms.free
        || terms.instead.is_some()
        || terms.spell.is_some()
        || terms.counters_for_mana_value.is_some()
        || free_below.is_some()
        || *within_x
        || *any_number
        || !matches!(face, CastFace::Up)
}

#[test]
fn cast_conditions_cannot_read_this_permanent_even_inside_another_condition() {
    use crate::{CardDef, Condition, Objects, definition::Shape};
    static FACES: &[Face] =
        &[Face::EMPTY.cast_only_if(&Condition::Not(&Condition::OnBattlefield(Objects::This)))];
    let def = CardDef {
        name: "Test",
        shape: Shape::Single,
        faces: FACES,
        tokens: &[],
    };
    assert_eq!(def.check(), Err(Malformed::CastCondition));
}

#[test]
fn disguise_belongs_on_any_permanent_card_and_megamorph_on_a_creature() {
    use crate::{CardDef, Types, definition::Shape, mana};
    const DISGUISE: &[CastingOption] = &[CastingOption::Disguise(Cost::mana(mana("{3}")))];
    const MEGAMORPH: &[CastingOption] = &[CastingOption::Megamorph(Cost::mana(mana("{3}")))];
    const fn face(types: Types, casting: &'static [CastingOption]) -> Face {
        Face {
            types,
            casting,
            ..Face::EMPTY
        }
    }
    static LAND: &[Face] = &[face(Types::LAND, DISGUISE)];
    static ARTIFACT: &[Face] = &[face(Types::ARTIFACT, DISGUISE)];
    static SORCERY: &[Face] = &[face(Types::SORCERY, DISGUISE)];
    static MORPHING_LAND: &[Face] = &[face(Types::LAND, MEGAMORPH)];
    let check = |faces| {
        CardDef {
            name: "Test",
            shape: Shape::Single,
            faces,
            tokens: &[],
        }
        .check()
    };
    assert_ne!(check(LAND), Err(Malformed::FaceDownCost));
    assert_ne!(check(ARTIFACT), Err(Malformed::FaceDownCost));
    assert_eq!(check(SORCERY), Err(Malformed::FaceDownCost));
    assert_eq!(check(MORPHING_LAND), Err(Malformed::FaceDownCost));
}

#[test]
fn a_face_lists_at_most_the_casting_options_a_cast_can_name() {
    use crate::{CardDef, definition::Shape, mana};
    const WARP: CastingOption = CastingOption::warp(mana("{U}"));
    static MOST: &[Face] = &[Face {
        casting: &[WARP; crate::Castings::MOST],
        ..Face::EMPTY
    }];
    static MORE: &[Face] = &[Face {
        casting: &[WARP; crate::Castings::MOST + 1],
        ..Face::EMPTY
    }];
    let def = |faces| CardDef {
        name: "Test",
        shape: Shape::Single,
        faces,
        tokens: &[],
    };
    assert_ne!(def(MOST).check(), Err(Malformed::TooManyCastingOptions));
    assert_eq!(def(MORE).check(), Err(Malformed::TooManyCastingOptions));
}

#[test]
fn a_face_has_one_cost_of_those_that_share_a_code_and_a_teamwork_cost_in_range() {
    use crate::{CardDef, definition::Shape};
    const fn face(casting: &'static [CastingOption]) -> Face {
        Face {
            casting,
            ..Face::EMPTY
        }
    }
    static ONE: &[Face] = &[face(&[CastingOption::Teamwork(10), CastingOption::Bargain])];
    static TWO: &[Face] = &[face(&[
        CastingOption::Teamwork(2),
        CastingOption::Evidence(4),
    ])];
    static NONE: &[Face] = &[face(&[CastingOption::Teamwork(0)])];
    static LARGE: &[Face] = &[face(&[CastingOption::Teamwork(11)])];
    static LARGE_FLASH: &[Face] = &[face(&[CastingOption::TeamworkFlash(11)])];
    let check = |faces| {
        CardDef {
            name: "Test",
            shape: Shape::Single,
            faces,
            tokens: &[],
        }
        .check()
    };
    assert!(!matches!(
        check(ONE),
        Err(Malformed::Paid | Malformed::Cost)
    ));
    assert_eq!(check(TWO), Err(Malformed::Paid));
    assert_eq!(check(NONE), Err(Malformed::Cost));
    assert_eq!(check(LARGE), Err(Malformed::Cost));
    assert_eq!(check(LARGE_FLASH), Err(Malformed::Cost));
}

/// Whether an ability of `face` permits casting its card from `zone`.
const fn permits_self_cast(face: &Face, zone: crate::Zone) -> bool {
    let mut i = 0;
    while i < face.abilities.len() {
        if let Some(from) = face.abilities[i].self_cast_zone()
            && from as u8 == zone as u8
        {
            return true;
        }
        i += 1;
    }
    false
}

/// A cost paid any number of times is mana, and the count is kept only on a spell. The cast asks for
/// it only where no keyword asks how often to pay another cost.
const fn check_repeated_cost(cost: crate::ManaCost, face: &Face) -> Checked {
    let spell = crate::Types::INSTANT.union(crate::Types::SORCERY);
    if super::costs::no_mana(&Cost::mana(cost))
        || cost.x > 0
        || face.multikicked()
        || asks_another_number(face)
        || spell.intersection(face.types).is_empty()
    {
        return Err(Malformed::Cost);
    }
    Ok(())
}

/// Whether `face` has a keyword that asks how often to pay its cost: replicate or squad.
const fn asks_another_number(face: &Face) -> bool {
    let mut i = 0;
    while i < face.casting.len() {
        if matches!(
            face.casting[i],
            CastingOption::Replicate { .. } | CastingOption::Squad(_) | CastingOption::SquadCost(_)
        ) {
            return true;
        }
        i += 1;
    }
    false
}

#[test]
fn a_spell_ability_that_no_cast_reaches_is_refused() {
    use crate::{CardDef, definition::Shape, mana};
    const TWO: &[Ability] = &[Ability::spell(), Ability::spell()];
    static UNREACHED: &[Face] = &[Face {
        abilities: TWO,
        ..Face::EMPTY
    }];
    static OVERLOADED: &[Face] = &[Face {
        abilities: TWO,
        casting: &[CastingOption::overload(mana("{U}"), 1)],
        ..Face::EMPTY
    }];
    let def = |faces| CardDef {
        name: "Test",
        shape: Shape::Single,
        faces,
        tokens: &[],
    };
    assert_eq!(
        def(UNREACHED).check(),
        Err(Malformed::UnreachedSpellAbility)
    );
    assert_ne!(
        def(OVERLOADED).check(),
        Err(Malformed::UnreachedSpellAbility)
    );
}
