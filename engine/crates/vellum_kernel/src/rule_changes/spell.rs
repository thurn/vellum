//! Classification of spell timing and cost rules.
//!
//! Implements: none. Validates the spell filters used by rule changes.

use vellum_card::{
    AbilityCost, AbilitySources, Amount, Comparison, Filter, Governed, Objects, Stat, StatValue,
    TriggerCause, When,
};

use super::{RuleKind, Unchecked, of_a_permanent};

/// [`RuleKind::of`] for a change to what casting the spells `spells` accepts costs: a change
/// to the total cost, or an alternative cost. An alternative cost of mana is one that a cast names
/// by its number ([`vellum_card::KeyedGrants`]), as it names a keyword's. No code asks for an X
/// in one, or counts the spells one of them is for, and only one of them may be for one spell
/// each turn.
pub(super) fn of_cost(what: Governed, spells: Filter) -> Result<RuleKind, Unchecked> {
    if matches!(what, Governed::SpellCosts { .. })
        && matches!(
            spells,
            Filter::Chosen(vellum_card::ChosenKind::CardName | vellum_card::ChosenKind::CardType)
        )
    {
        return Ok(RuleKind::SpellCost);
    }
    // "Creature spells of the chosen type cost {2} less": the permanent that makes the change has
    // the value, so the reader asks each of them (`vellum_rules`' `spell_cost::chosen`).
    if matches!(what, Governed::SpellCosts { nth: None, .. })
        && of_chosen_type_and_characteristics(spells)
    {
        return Ok(RuleKind::SpellCost);
    }
    // "Spells that target this creature cost {2} more": what a spell targets is read as its
    // cost is determined, after its targets are chosen (`vellum_rules`' `spell_cost`).
    if matches!(what, Governed::SpellCosts { .. })
        && spells.reads_spell_targets()
        && of_targets_and_characteristics(spells)
    {
        return Ok(RuleKind::SpellCost);
    }
    // "Spells you cast from your graveyard cost {2} less": the zone is read of the spell as its
    // cost is determined (`vellum_rules`' `spell_cost`).
    if matches!(what, Governed::SpellCosts { .. }) && of_cast_zone_and_characteristics(spells) {
        return Ok(RuleKind::SpellCost);
    }
    // "The first kicked spell you cast each turn costs {1} less": the caster announces the kicker
    // before the cost is determined (`vellum_rules`' `Spelled`).
    if matches!(what, Governed::SpellCosts { .. }) && of_kicked_and_characteristics(spells) {
        return Ok(RuleKind::SpellCost);
    }
    // "Creature spells you cast with power 4 or greater cost {2} less": the power is read of the
    // spell as its cost is determined (`vellum_rules`' `Spelled`).
    if matches!(what, Governed::SpellCosts { .. }) && of_power_and_characteristics(spells) {
        return Ok(RuleKind::SpellCost);
    }
    // "Spells you cast but don't own cost {1} less to cast": whether the caster owns the spell is
    // read of the object being cast as its cost is determined (`vellum_rules`' `Spelled`).
    if matches!(what, Governed::SpellCosts { .. }) && of_owner_and_characteristics(spells) {
        return Ok(RuleKind::SpellCost);
    }
    // "Your commander costs {1} less": whether the spell is one, and whose, is read of the card
    // being cast and the controller of the permanent that makes the change (`vellum_rules`'
    // `spell_cost::chosen`).
    if matches!(what, Governed::SpellCosts { nth: None, .. })
        && spells == Filter::YOUR_COMMANDER_CARD
    {
        return Ok(RuleKind::SpellCost);
    }
    // "Spells you cast that share a card type with the exiled card cost {2} less": the permanent
    // that makes the change has the card, so the reader asks each of them (`vellum_rules`'
    // `spell_cost::chosen`).
    if matches!(what, Governed::SpellCosts { nth: None, .. })
        && of_linked_exile_and_characteristics(spells)
    {
        return Ok(RuleKind::SpellCost);
    }
    // "Creature spells you cast with mana value 6 or greater cost {2} less": the reader of a
    // change to what a spell costs tries each X at which the change could start to apply
    // (`vellum_rules`' `SpellCosts::last_x_cost_drop`).
    let values = if matches!(what, Governed::SpellCosts { .. }) {
        ManaValues::Bounded
    } else {
        ManaValues::AtMost
    };
    // "You may cast spells with mana value less than or equal to the number of lands you control
    // without paying their mana costs": the reader of a free cost counts the permanents
    // (`vellum_rules`' `free_under`).
    let free_by_count = matches!(
        what,
        Governed::AlternativeCost {
            cost: None,
            nth: None,
            ..
        }
    ) && spells.mana_value_at_most_casters().is_some();
    // "You may pay {0} rather than pay the mana cost for a spell you cast with mana value X or
    // less, where X is the number of time counters on this": the reader of the cost counts them
    // on the permanent that offers it (`vellum_rules`' `granted`).
    let up_to_counted = matches!(
        what,
        Governed::AlternativeCost {
            cost: Some(_),
            nth: None,
            ..
        }
    ) && matches!(
        spells,
        Filter::Stat {
            stat: Stat::ManaValue,
            cmp: Comparison::AtMost,
            value: StatValue::Amount(_),
        }
    );
    if !free_by_count && !up_to_counted && !of_spell_characteristics(spells, values) {
        return Err(Unchecked::Filter);
    }
    if let Governed::AlternativeCost {
        cost,
        nth,
        own_turn,
        once_each_turn,
        ..
    } = what
    {
        match cost {
            None if !once_each_turn => Ok(RuleKind::AlternativeCost),
            Some(cost) if cost.x == 0 && nth.is_none() && !own_turn => Ok(RuleKind::KeyedCost),
            None | Some(_) => Err(Unchecked::Rule),
        }
    } else {
        Ok(RuleKind::SpellCost)
    }
}

/// [`RuleKind::of`] for a change to when the spells `filter` accepts may be cast, for players
/// a check can read if `supported_players`.
pub(super) fn of_casting(
    filter: Filter,
    when: When,
    supported_players: bool,
) -> Result<RuleKind, Unchecked> {
    let supported_filter = if when == When::Never && filter.is_mana_value_of_that_spell() {
        // The number is kept with the rule as the effect begins (see CR 608.2h).
        true
    } else if when == When::Never && filter.is_of_chosen_mana_value() {
        of_chosen_mana_value(filter)
    } else if when == When::Never
        && (filter.is_of_chosen_color() || filter.is_of_chosen_card_type())
    {
        of_chosen_color_or_type(filter)
    } else if when == When::Never && filter.is_of_last_spells_color() {
        of_last_spells_color(filter)
    } else if when == When::Never && filter.has_mana_value_parity() {
        of_mana_value_parity(filter)
    } else if when == When::Never && filter.has_cast_mana_value_limit() {
        of_cast_prohibition(filter)
    } else if when == When::AsInstant && of_chosen_creature_type(filter) {
        true
    } else {
        of_a_spells_characteristics(filter)
    };
    if !supported_filter {
        return Err(Unchecked::Filter);
    }
    if !supported_players {
        return Err(Unchecked::Players);
    }
    Ok(match when {
        When::OnlyAsSorcery => RuleKind::CastOnlyAsSorcery,
        When::AsInstant => RuleKind::CastAsInstant,
        // A ban on casting, for each player whose turn it isn't.
        When::Never | When::OnlyOnOwnTurn => RuleKind::CantCast,
        When::AsUsual | When::Optionally => return Err(Unchecked::Rule),
    })
}

/// "Noncreature spells with mana value equal to the chosen number": the number, which the
/// permanent that makes the change chose, and otherwise only what a spell is by its own
/// characteristics (the rules' `rule_change::cast_limit`).
fn of_chosen_mana_value(filter: Filter) -> bool {
    if let Filter::All(filters) = filter {
        filters.iter().copied().all(of_chosen_mana_value)
    } else {
        filter.is_of_chosen_mana_value() || of_spell_characteristics(filter, ManaValues::None)
    }
}

/// "Spells of the chosen color" or "of the chosen type": the color or card type, which the
/// permanent that makes the change chose, and otherwise only what a spell is by its own
/// characteristics (the rules' `rule_change::cast_limit`). A permanent chooses one of the two.
fn of_chosen_color_or_type(filter: Filter) -> bool {
    if filter.is_of_chosen_color() && filter.is_of_chosen_card_type() {
        false
    } else if let Filter::All(filters) = filter {
        filters.iter().copied().all(of_chosen_color_or_type)
    } else {
        filter.is_of_chosen_color()
            || filter.is_of_chosen_card_type()
            || of_spell_characteristics(filter, ManaValues::None)
    }
}

/// "Spells that share a color with the spell most recently cast this turn": the colors, which the
/// game keeps ([`crate::state::State::last_spell_colors`]), and otherwise only what a spell is by
/// its own characteristics (the rules' `rule_change::cast_limit`).
fn of_last_spells_color(filter: Filter) -> bool {
    if let Filter::All(filters) = filter {
        filters.iter().copied().all(of_last_spells_color)
    } else {
        filter.is_of_last_spells_color() || of_spell_characteristics(filter, ManaValues::None)
    }
}

/// "Spells with even mana values": an odd or even mana value, and otherwise only what a spell is by
/// its own characteristics. It recurs at every second X or at all of them, so nothing else in the
/// filter may compare the mana value, and a negated comparison is refused too.
fn of_mana_value_parity(filter: Filter) -> bool {
    if let Filter::All(filters) | Filter::AnyOf(filters) = filter {
        filters.iter().copied().all(of_mana_value_parity)
    } else {
        filter.is_mana_value_parity() || of_spell_characteristics(filter, ManaValues::None)
    }
}

/// An upper limit must stay violated as X grows. A negated upper limit or a second
/// mana-value comparison can require a different search for legal X choices.
fn of_cast_prohibition(filter: Filter) -> bool {
    if let Filter::Stat {
        stat: Stat::ManaValue,
        cmp: Comparison::MoreThan,
        value: StatValue::Amount(amount),
    } = filter
    {
        matches!(amount, Amount::Fixed(_)) || amount.counts_casters_lands()
    } else if let Filter::All(filters) | Filter::AnyOf(filters) = filter {
        filters.iter().copied().all(of_cast_prohibition)
    } else {
        of_spell_characteristics(filter, ManaValues::None)
    }
}

/// Whether a filter asks for the zones a spell is cast from ([`Filter::is_cast_zone`]), itself or
/// in a conjunction, and otherwise only for what the spell is by its own characteristics. The
/// zones and the characteristics are read apart, so an alternative may not mix them.
pub(super) fn of_cast_zone_and_characteristics(filter: Filter) -> bool {
    if filter.is_cast_zone() {
        return true;
    }
    if let Filter::All(filters) = filter {
        filter.asks_cast_zone()
            && (filters.iter()).all(|&f| {
                f.is_owned_by_anyone()
                    || of_cast_zone_and_characteristics(f)
                    || of_a_spells_characteristics(f)
            })
    } else {
        false
    }
}

/// Whether a filter asks for the creature type chosen for the permanent that says it, itself or in
/// a conjunction with spell characteristics ("the next spell of the chosen type you cast this turn
/// can be cast as though it had flash").
fn of_chosen_creature_type(filter: Filter) -> bool {
    let is_chosen = |f: Filter| f == Filter::Chosen(vellum_card::ChosenKind::CreatureType);
    if let Filter::All(filters) = filter {
        filters.iter().any(|&f| is_chosen(f))
            && filters
                .iter()
                .all(|&f| is_chosen(f) || of_spell_characteristics(f, ManaValues::None))
    } else {
        is_chosen(filter)
    }
}

/// Whether a filter asks for the creature type chosen for the permanent that says it, or for a
/// creature type shared with that permanent, itself or in a conjunction, and otherwise only for what the spell is by its own characteristics. None of
/// them is its mana value, whose X the reader of a change to what a spell costs tries with no
/// permanent at hand.
fn of_chosen_type_and_characteristics(filter: Filter) -> bool {
    let of_the_type = |f: Filter| {
        f == Filter::Chosen(vellum_card::ChosenKind::CreatureType)
            || f == Filter::SharesCreatureTypeWithThis
    };
    if let Filter::All(filters) = filter {
        filters.iter().any(|&f| of_the_type(f))
            && (filters.iter())
                .all(|&f| of_the_type(f) || of_spell_characteristics(f, ManaValues::None))
    } else {
        of_the_type(filter)
    }
}

/// Whether a filter asks if a spell shares a card type with a card exiled with the permanent that
/// says it, itself or in a conjunction, and otherwise only for what the spell is by its own
/// characteristics. None of them is its mana value, whose X the reader of a change to what a spell
/// costs tries with no permanent at hand.
fn of_linked_exile_and_characteristics(filter: Filter) -> bool {
    if let Filter::All(filters) = filter {
        filters.iter().any(is_of_linked_exile)
            && (filters.iter()).all(|f| is_of_linked_exile(f) || of_a_spell_whatever_x(*f))
    } else {
        is_of_linked_exile(&filter)
    }
}

/// Whether a filter is "that shares a card type with the exiled card".
const fn is_of_linked_exile(filter: &Filter) -> bool {
    matches!(
        filter,
        &Filter::SharesCardTypeWith(&Objects::ExiledWithThis)
    )
}

/// Whether a filter asks if a spell is kicked ([`Filter::WasKicked`]), itself or in a conjunction,
/// and otherwise only for what the spell is by its own characteristics. None of them is its mana
/// value, which the search for the X that lowers a cost reads of a spell without its kicker.
fn of_kicked_and_characteristics(filter: Filter) -> bool {
    if let Filter::All(filters) = filter {
        filters.contains(&Filter::WasKicked)
            && (filters.iter()).all(|&f| f == Filter::WasKicked || of_a_spell_whatever_x(f))
    } else {
        filter == Filter::WasKicked
    }
}

/// Whether a filter compares a spell's power with a number ([`is_of_power`]) or its toughness with
/// its power ([`is_against_own_power`]) in a conjunction, and otherwise asks only for what the spell is by its own characteristics. None of them is its mana
/// value, so no X changes the answer: the card table refuses a power defined by the card's own mana
/// value.
fn of_power_and_characteristics(filter: Filter) -> bool {
    if let Filter::All(filters) = filter {
        let of_power = |f: &Filter| is_of_power(f) || is_against_own_power(f);
        filters.iter().any(of_power)
            && (filters.iter()).all(|f| of_power(f) || of_a_spell_whatever_x(*f))
    } else {
        false
    }
}

/// Whether a filter asks whether the caster owns the spell ([`Filter::OwnedByController`]),
/// itself, negated or in a conjunction, and otherwise asks only for what the spell is by its own
/// characteristics. None of them is its mana value, which the search for the X that lowers a cost
/// reads without a spell object.
pub(super) fn of_owner_and_characteristics(filter: Filter) -> bool {
    let is_owner = |f: Filter| {
        matches!(
            f,
            Filter::OwnedByController | Filter::Not(&Filter::OwnedByController)
        )
    };
    if let Filter::All(filters) = filter {
        filters.iter().any(|&f| is_owner(f))
            && (filters.iter()).all(|&f| is_owner(f) || of_a_spell_whatever_x(f))
    } else {
        is_owner(filter)
    }
}

/// Whether a filter of the spells that can't be countered asks only what the reader has of a spell
/// on the stack: its characteristics, its power there compared with a number, and whether it was
/// cast, which tells a spell from a copy of one.
pub(super) fn of_a_spell_on_the_stack(filter: Filter) -> bool {
    let accepts = |part: Filter| {
        part == Filter::WasCast || is_of_power(&part) || of_a_spells_characteristics(part)
    };
    if let Filter::All(parts) = filter {
        parts.iter().copied().all(accepts)
    } else {
        accepts(filter)
    }
}

/// Whether what must have caused an ability to trigger can be read ([`TriggerCause`]): its filter
/// is of a permanent, or of the spell that a player cast or copied.
pub(super) fn of_a_cause(cause: TriggerCause) -> bool {
    cause.filter().is_none_or(|&filter| {
        if let TriggerCause::CastOrCopySpell(_) = cause {
            of_a_spell_on_the_stack(filter)
        } else {
            of_a_permanent(filter)
        }
    })
}

/// Whether a filter is "with toughness greater than its power", or another comparison of the two.
const fn is_against_own_power(filter: &Filter) -> bool {
    matches!(
        filter,
        Filter::Stat {
            stat: Stat::Toughness,
            value: StatValue::OwnPower,
            ..
        }
    )
}

/// Whether a filter is "with power N or greater", or another comparison of power with a number.
const fn is_of_power(filter: &Filter) -> bool {
    matches!(
        filter,
        Filter::Stat {
            stat: Stat::Power,
            value: StatValue::Number(_),
            ..
        }
    )
}

/// Whether a filter asks only for what a spell targets ([`Filter::Targets`]) and what it is
/// by its own characteristics.
#[allow(clippy::too_many_lines, reason = "one arm per filter")]
fn of_targets_and_characteristics(filter: Filter) -> bool {
    match filter {
        Filter::Targets { .. } => true,
        Filter::All(filters) | Filter::AnyOf(filters) => {
            filters.iter().all(|&f| of_targets_and_characteristics(f))
        }
        Filter::Not(&Filter::Targets { .. }) => false,
        Filter::Not(_)
        | Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::Historic
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::Colored
        | Filter::ColorNotedInDraft
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Tapped
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayerOrPlaneswalkers(_)
        | Filter::AttackingAlone
        | Filter::AttackingPlayer(_)
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::CameUnderControlThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::GraveArrival(_)
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::RepresentedByCard
        | Filter::SpellCastOrdinalThisTurn(_)
        | Filter::HasDealtDamage
        | Filter::HasDealtCombatDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::AttackedYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredSinceYourLastTurnEnded
        | Filter::EnteredUnderYouThisTurn
        | Filter::PutPlusOneCounterOnThisTurn
        | Filter::PutCounterOnThisTurn
        | Filter::AttackedThisCombat
        | Filter::EnlistedThisCombat
        | Filter::TurnedUpThisTurn
        | Filter::Past(_)
        | Filter::ActivatedThisTurn
        | Filter::CouldHaveAttackedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep
        | Filter::WithCounter(_)
        | Filter::CountersAtLeast(..)
        | Filter::Token
        | Filter::Commander
        | Filter::NameFirstPrintedIn(_)
        | Filter::Named(_)
        | Filter::SameNameAs(_)
        | Filter::SameNameAsSplicedOnto(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesColorWithObjects(_)
        | Filter::SharesOneOf(..)
        | Filter::CouldBeTargetedBy(_)
        | Filter::TargetedByAbilityOf(_)
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::OneOf(_)
        | Filter::CreatedWithThis
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        | Filter::Stat { .. }
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::ManaCostHasColor(_)
        | Filter::HasPhyrexianMana
        | Filter::Keywords(_)
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::Goaded
        | Filter::Renowned
        | Filter::Suspected
        | Filter::Prepared
        | Filter::Greatest(..)
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::GreatestOfController(..)
        | Filter::GreatestAmong(..)
        | Filter::ControllerControls(_)
        | Filter::ControllerHasAtMost(..)
        | Filter::LeastOfController(..)
        | Filter::Least(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::SharesColorWith(_)
        | Filter::SharesColorWithLibraryTop
        | Filter::SharesMostCommonColor
        | Filter::SharesColorWithLastSpellCast
        | Filter::SharesColorWithActivationMana
        | Filter::SharesLandTypeWith(_)
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::Saddled
        | Filter::HasFlashback
        | Filter::HasFreerunning
        | Filter::HasDisguise
        | Filter::HasMadness
        | Filter::HasMorph
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasCascade
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::HasCycling
        | Filter::HasUnearth
        | Filter::HasLevelUp
        | Filter::HasModular
        | Filter::HasFading
        | Filter::HasSuspend
        | Filter::CommanderKeyword(_)
        | Filter::HasAdventure
        | Filter::EnchantsCreature
        | Filter::DoubleFaced
        | Filter::Modal
        | Filter::CastFrom(_)
        | Filter::CrewedByThisThisTurn
        | Filter::BandedWithThis
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::CrewedThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::EquippedWith(_)
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::EnchantedByAnother
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasTapAbility
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::InZone(_) => of_a_spells_characteristics(filter),
    }
}

/// Which comparisons of a spell's mana value a rule change may make. The mana value of a spell
/// with {X} rises with X, so a rule that a larger X could start to apply to needs its reader
/// to try every X.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ManaValues {
    None,
    /// "With mana value N or less", which only the least X can meet.
    AtMost,
    /// Any comparison with a number, for a cost change whose reader tries each X that could start
    /// or end it: past the number, no larger X changes the answer, as one that is prime could.
    Bounded,
    /// Any comparison, for a permission whose reader finds the least X it accepts.
    Any,
}

/// Whether a filter asks only for what a spell is by its own characteristics, which is all
/// that is read of a spell a player has yet to cast.
pub(super) fn of_a_spells_characteristics(filter: Filter) -> bool {
    of_spell_characteristics(filter, ManaValues::AtMost)
}

/// [`of_a_spells_characteristics`] for a filter that reads no mana value, which X may change.
pub(super) fn of_a_spell_whatever_x(filter: Filter) -> bool {
    of_spell_characteristics(filter, ManaValues::None)
}

/// [`of_library_casts`], or in a conjunction with the creature type that the permanent that lets
/// the player cast chose as it entered ("creature spells of the chosen type"): the reader asks each
/// permanent that does.
pub(super) fn of_library_casts_or_the_chosen_type(filter: Filter) -> bool {
    let of_the_type = |f: Filter| f == Filter::Chosen(vellum_card::ChosenKind::CreatureType);
    if let Filter::All(parts) = filter {
        (parts.iter()).all(|&part| of_the_type(part) || of_library_casts(part))
    } else {
        of_the_type(filter) || of_library_casts(filter)
    }
}

/// [`of_a_spells_characteristics`] for the spells a player may cast from the top of their
/// library, whose mana value may be compared in any way ("with mana value 4 or greater"), and
/// whose power, one part of a conjunction, with a number ("creature spells with power 2 or
/// less"): the reader has the card to read it of. They may also be those that share a card type
/// with a card exiled with the permanent that permits the cast, itself or as a part of a
/// conjunction: the reader asks each permanent that does.
pub(super) fn of_library_casts(filter: Filter) -> bool {
    if let Filter::All(parts) = filter {
        (parts.iter()).all(|part| {
            is_of_power(part)
                || is_of_linked_exile(part)
                || of_spell_characteristics(*part, ManaValues::Any)
        })
    } else {
        is_of_linked_exile(&filter) || of_spell_characteristics(filter, ManaValues::Any)
    }
}

#[allow(clippy::too_many_lines, reason = "one arm per filter")]
fn of_spell_characteristics(filter: Filter, values: ManaValues) -> bool {
    match filter {
        Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::Historic
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::Colored
        | Filter::ColorNotedInDraft
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::NameFirstPrintedIn(_)
        | Filter::Named(_)
        | Filter::Keywords(_)
        | Filter::FaceDown
        | Filter::HasAdventure
        | Filter::EnchantsCreature
        | Filter::HasFreerunning
        | Filter::HasForetell
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasCascade
        | Filter::HasCycling
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::ManaCostHasColor(_)
        | Filter::HasPhyrexianMana => true,
        Filter::Stat {
            stat: Stat::ManaValue,
            cmp,
            value: StatValue::Number(_),
        } => match values {
            ManaValues::None => false,
            ManaValues::AtMost => cmp == Comparison::AtMost,
            ManaValues::Bounded => cmp != Comparison::Prime,
            ManaValues::Any => true,
        },
        // No bound says which mana values are odd or even, as none says which are prime.
        Filter::Stat {
            stat: Stat::ManaValue,
            value: StatValue::Odd | StatValue::Even,
            ..
        } => values == ManaValues::Any,
        // A face doesn't say whether its card has another.
        Filter::DoubleFaced
        | Filter::Transformed
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayerOrPlaneswalkers(_)
        | Filter::AttackingAlone
        | Filter::AttackingPlayer(_)
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::CameUnderControlThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::GraveArrival(_)
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::RepresentedByCard
        | Filter::SpellCastOrdinalThisTurn(_)
        | Filter::HasDealtDamage
        | Filter::HasDealtCombatDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::AttackedYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredSinceYourLastTurnEnded
        | Filter::EnteredUnderYouThisTurn
        | Filter::PutPlusOneCounterOnThisTurn
        | Filter::PutCounterOnThisTurn
        | Filter::AttackedThisCombat
        | Filter::EnlistedThisCombat
        | Filter::TurnedUpThisTurn
        | Filter::Past(_)
        | Filter::ActivatedThisTurn
        | Filter::CouldHaveAttackedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep
        | Filter::WithCounter(_)
        | Filter::CountersAtLeast(..)
        | Filter::Tapped
        | Filter::Token
        | Filter::Nameless
        | Filter::Commander
        | Filter::Stat { .. }
        | Filter::HasWarp
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::Goaded
        | Filter::Renowned
        | Filter::Suspected
        | Filter::Prepared
        | Filter::Greatest(..)
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::GreatestOfController(..)
        | Filter::GreatestAmong(..)
        | Filter::ControllerControls(_)
        | Filter::ControllerHasAtMost(..)
        | Filter::LeastOfController(..)
        | Filter::Least(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::SharesColorWith(_)
        | Filter::SharesColorWithLibraryTop
        | Filter::SharesMostCommonColor
        | Filter::SharesColorWithLastSpellCast
        | Filter::SharesColorWithActivationMana
        | Filter::SharesLandTypeWith(_)
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::Saddled
        | Filter::HasFlashback
        | Filter::HasDisguise
        | Filter::HasMadness
        | Filter::HasMorph
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::HasUnearth
        | Filter::HasLevelUp
        | Filter::HasModular
        | Filter::HasFading
        | Filter::HasSuspend
        | Filter::CommanderKeyword(_)
        | Filter::Modal
        | Filter::CastFrom(_)
        | Filter::CrewedByThisThisTurn
        | Filter::BandedWithThis
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::CrewedThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::EquippedWith(_)
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::EnchantedByAnother
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasTapAbility
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::SameNameAs(_)
        | Filter::SameNameAsSplicedOnto(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesColorWithObjects(_)
        | Filter::SharesOneOf(..)
        | Filter::CouldBeTargetedBy(_)
        | Filter::TargetedByAbilityOf(_)
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::OneOf(_)
        | Filter::CreatedWithThis
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        | Filter::Targets { .. }
        | Filter::SharesColorWithThis
        | Filter::InZone(_) => false,
        Filter::Not(filter) => of_spell_characteristics(*filter, values),
        Filter::All(filters) | Filter::AnyOf(filters) => filters
            .iter()
            .all(|&filter| of_spell_characteristics(filter, values)),
    }
}

/// [`RuleKind::of`] for a change to what activating the activated abilities of some sources
/// costs, which changes the cost as the rules already have the abilities activated: of the
/// permanents a filter accepts, read for the controller of the permanent with the ability, of
/// the permanent an Aura or Equipment is attached to, of the sources with the name chosen for
/// the permanent with the ability, of the cards in that player's graveyard that a filter accepts
/// by what they are, or of every source.
pub(super) fn of_ability_cost(cost: AbilityCost, when: When) -> Result<RuleKind, Unchecked> {
    match (cost.sources, when) {
        (_, When::Never | When::OnlyAsSorcery | When::OnlyOnOwnTurn | When::AsInstant) => {
            Err(Unchecked::Rule)
        }
        (AbilitySources::Matching(filter) | AbilitySources::Others(filter), _)
            if !vellum_card::names_maker(&filter) && !super::of_a_permanent(filter) =>
        {
            Err(Unchecked::Filter)
        }
        (AbilitySources::PowerUp, _) => Err(Unchecked::Rule),
        (AbilitySources::GraveyardMatching(filter), _) if !of_a_spells_characteristics(*filter) => {
            Err(Unchecked::Filter)
        }
        (
            AbilitySources::Matching(_)
            | AbilitySources::GraveyardMatching(_)
            | AbilitySources::Others(_)
            | AbilitySources::InZone(_)
            | AbilitySources::Named(_)
            | AbilitySources::AttachedTo
            | AbilitySources::ChosenPermanent
            | AbilitySources::Any,
            _,
        ) => Ok(RuleKind::AbilityCost),
    }
}
