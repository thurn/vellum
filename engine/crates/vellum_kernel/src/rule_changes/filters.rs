//! The filters a rule change may read, by what reads them.
//!
//! Implements: none. Classifies the filters of rule changes described by card definitions.

use vellum_card::{ChosenKind, CostPart, Filter, StatValue};

use super::spell::of_a_spell_whatever_x;

/// Whether `filter` is one [`of_a_permanent`], or asks beside that for "the same name as this
/// creature" ([`Filter::SameNameAs`] of [`vellum_card::Objects::This`]), the permanent whose static
/// ability makes the change. Its reader passes that permanent as X
/// ([`crate::filter::names_as_x`]).
pub(super) fn of_a_permanent_or_its_makers_name(filter: Filter) -> bool {
    if let Filter::All(filters) = filter {
        filters
            .iter()
            .all(|&filter| of_a_permanent_or_its_makers_name(filter))
    } else {
        matches!(filter, Filter::SameNameAs(vellum_card::Objects::This)) || of_a_permanent(filter)
    }
}

/// [`of_a_permanent_or_its_makers_name`], or "with power less than [this]'s power": the reader of
/// a goaded group passes the power of the permanent whose static ability goads
/// ([`State::goaders_of`](crate::state::State::goaders_of)).
pub(super) fn of_a_permanent_or_its_makers(filter: Filter) -> bool {
    if let Filter::All(filters) = filter {
        filters
            .iter()
            .all(|&filter| of_a_permanent_or_its_makers(filter))
    } else {
        matches!(
            filter,
            Filter::Stat {
                value: StatValue::SourcePower,
                ..
            }
        ) || of_a_permanent_or_its_makers_name(filter)
    }
}

/// Whether a filter of the permanents whose abilities can't be activated reads only what a
/// permanent is and the controller of the permanent that makes the change: no chosen value, no
/// X and no other object. A rule change's reader passes no chosen value.
#[allow(clippy::too_many_lines, reason = "one arm per filter")]
pub(super) fn of_a_permanent(filter: Filter) -> bool {
    match filter {
        // What a spell targets is no permanent's.
        Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        | Filter::SameNameAs(_)
        | Filter::SameNameAsSplicedOnto(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesColorWithObjects(_)
        | Filter::SharesOneOf(..)
        | Filter::CouldBeTargetedBy(_)
        | Filter::PaidWithManaFrom(_)
        | Filter::SpellCastOrdinalThisTurn(_)
        | Filter::LastCardDrawnThisTurn
        | Filter::TargetedByAbilityOf(_)
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::AttackingSameAs(_)
        | Filter::OneOf(_)
        | Filter::CreatedWithThis
        | Filter::Targets { .. }
        | Filter::SharesColorWithThis
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::CrewedThisThisTurn
        | Filter::EnchantedByAnother
        | Filter::SharesCreatureTypeWithThis => false,
        // A printed number, the permanent's own power, or whether its number is odd or even: X, the source's power and an amount are
        // another object's or a resolution's.
        Filter::Stat { value, .. } => {
            matches!(
                value,
                StatValue::Number(_) | StatValue::OwnPower | StatValue::Odd | StatValue::Even
            )
        }
        Filter::Any
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasTapAbility
        | Filter::HasRampage
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::Historic
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::Colored
        | Filter::ColorNotedInDraft(_)
        | Filter::CreatureTypeNotedInDraft(_)
        | Filter::CreatureTypeCountAtLeast(_)
        | Filter::NameFirstPrintedIn(_)
        | Filter::Named(_)
        | Filter::NameNotedInDraft(_)
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::ManaCostHasColor(_)
        | Filter::HasPhyrexianMana
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayerOrPlaneswalkers(_)
        | Filter::AttackingAlone
        | Filter::AttackingAnotherPlayerThan(_)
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
        | Filter::ExiledWithCardsNamed(_)
        | Filter::GraveArrival(_)
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::Goaded
        | Filter::Renowned
        | Filter::Stickered(_)
        | Filter::Suspected
        | Filter::Prepared
        | Filter::Greatest(..)
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::GreatestOfController(..)
        | Filter::GreatestAmong(..)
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
        | Filter::HasProtection
        | Filter::HasPartner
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
        | Filter::HasCumulativeUpkeep
        | Filter::HasSuspend
        | Filter::CommanderKeyword(_)
        | Filter::HasAdventure
        | Filter::EnchantsCreature
        | Filter::DoubleFaced
        | Filter::Modal
        | Filter::CastFrom(_)
        | Filter::CrewedByThisThisTurn
        | Filter::BandedWithThis
        | Filter::DealtDamageByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::CastThisTurnByYou
        | Filter::RepresentedByCard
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
        | Filter::Commander
        | Filter::Keywords(_)
        | Filter::InZone(_) => true,
        Filter::Not(filter)
        | Filter::EquippedWith(filter)
        | Filter::ControllerControls(filter)
        | Filter::ControllerHasAtMost(_, filter) => of_a_permanent(*filter),
        Filter::All(filters) | Filter::AnyOf(filters) => {
            filters.iter().all(|&filter| of_a_permanent(filter))
        }
    }
}

/// [`of_a_permanent`], or in a conjunction with the color that the permanent that makes the change
/// chose. The reader of the bans on attacking its controller passes that value.
pub(super) fn of_a_permanent_or_the_chosen_color(filter: Filter) -> bool {
    if let Filter::All(filters) = filter {
        (filters.iter().copied()).all(of_a_permanent_or_the_chosen_color)
    } else {
        filter == Filter::Chosen(ChosenKind::Color) || of_a_permanent(filter)
    }
}

/// [`of_a_permanent`], or in a conjunction with the creature type that the permanent that makes the
/// change chose. The readers of the abilities that trigger an additional time (the rules'
/// `said_to_trigger_again`) and of the creatures that must attack pass that value.
pub(super) fn of_a_permanent_or_the_chosen_type(filter: Filter) -> bool {
    if let Filter::All(filters) = filter {
        (filters.iter().copied()).all(of_a_permanent_or_the_chosen_type)
    } else {
        filter == Filter::Chosen(ChosenKind::CreatureType) || of_a_permanent(filter)
    }
}

/// [`of_a_permanent`], or in a conjunction with the parity (odd or even) chosen earlier in the
/// same resolution. The reader of creatures that can't block passes that value from
/// [`crate::effects::Continuous::RuleBy`].
pub(super) fn of_a_permanent_or_the_chosen_parity(filter: Filter) -> bool {
    if let Filter::All(filters) = filter {
        (filters.iter().copied()).all(of_a_permanent_or_the_chosen_parity)
    } else {
        filter == Filter::Chosen(ChosenKind::Parity) || of_a_permanent(filter)
    }
}

/// Whether `filter` is [`of_a_permanent`], but for a comparison of a stat with an amount, which a
/// resolving effect reads once as it starts the rule (see CR 608.2h) and keeps with it
/// ([`crate::effects::Continuous::RuleBy`]).
pub(super) fn of_a_permanent_or_an_amount(filter: Filter) -> bool {
    if let Filter::All(filters) = filter {
        (filters.iter().copied()).all(of_a_permanent_or_an_amount)
    } else {
        matches!(
            filter,
            Filter::Stat {
                value: StatValue::Amount(_),
                ..
            }
        ) || of_a_permanent(filter)
    }
}

/// Whether `filter` is [`of_a_permanent`] but for leaving out what the instruction before acted on
/// ([`Filter::spares_those`]), which the effect that starts the rule keeps with each of those.
pub(super) fn of_a_permanent_beside_those(filter: Filter) -> bool {
    let Filter::All(filters) = filter else {
        return false;
    };
    filters.iter().any(Filter::spares_those)
        && (filters.iter()).all(|filter| filter.spares_those() || of_a_permanent(*filter))
}

/// Whether `filter` is [`of_a_permanent`] but for leaving out a target
/// ([`Filter::spares_a_target`]), which the effect that starts the rule keeps with it
/// ([`crate::effects::Continuous::PlayerRuleWith`]).
pub(super) fn of_a_permanent_beside_a_target(filter: Filter) -> bool {
    let Filter::All(filters) = filter else {
        return false;
    };
    filters.iter().any(Filter::spares_a_target)
        && (filters.iter()).all(|filter| filter.spares_a_target() || of_a_permanent(*filter))
}

/// Whether a block filter needs the controller (see CR 109.5) or rules text (see CR 612.1)
/// of the object that makes it. A rule on another object keeps only its number.
#[allow(clippy::too_many_lines, reason = "one arm per filter")]
pub(super) fn reads_block_rule_source(filter: Filter) -> bool {
    match filter {
        Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::AttackingPlayer(_)
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::AttackedYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::DiscardedByYouThisTurn
        | Filter::ExiledWithCardsNamed(_)
        | Filter::GraveArrival(_)
        | Filter::EnteredSinceYourLastTurnEnded
        | Filter::EnteredUnderYouThisTurn
        | Filter::PutPlusOneCounterOnThisTurn
        | Filter::PutCounterOnThisTurn
        | Filter::ProtectedBy(_)
        | Filter::EnchantedByYou
        | Filter::SharesColorWithLibraryTop => true,
        Filter::Not(filter)
        | Filter::EquippedWith(filter)
        | Filter::ControllerControls(filter)
        | Filter::ControllerHasAtMost(_, filter) => reads_block_rule_source(*filter),
        Filter::All(filters) | Filter::AnyOf(filters) => {
            filters.iter().copied().any(reads_block_rule_source)
        }
        Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::Historic
        | Filter::Keywords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::SharesMostCommonColor
        | Filter::SharesColorWithLastSpellCast
        | Filter::SharesColorWithActivationMana
        | Filter::Colored
        | Filter::ColorNotedInDraft(_)
        | Filter::CreatureTypeNotedInDraft(_)
        | Filter::CreatureTypeCountAtLeast(_)
        | Filter::OwnedByController
        | Filter::Tapped
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayerOrPlaneswalkers(_)
        | Filter::AttackingAlone
        | Filter::AttackingAnotherPlayerThan(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::CameUnderControlThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::CastThisTurnByYou
        | Filter::RepresentedByCard
        | Filter::PaidWithManaFrom(_)
        | Filter::SpellCastOrdinalThisTurn(_)
        | Filter::HasDealtDamage
        | Filter::HasDealtCombatDamage
        | Filter::DealtDamageAsSourceThisTurn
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
        | Filter::NameNotedInDraft(_)
        | Filter::Stat { .. }
        | Filter::ManaCostIs(_)
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::ManaCostHasX
        | Filter::ManaCostHasColor(_)
        | Filter::HasPhyrexianMana
        | Filter::Goaded
        | Filter::Renowned
        | Filter::Stickered(_)
        | Filter::Suspected
        | Filter::Prepared
        | Filter::Greatest(..)
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::GreatestOfController(..)
        | Filter::GreatestAmong(..)
        | Filter::LeastOfController(..)
        | Filter::Least(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::SharesColorWith(_)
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
        | Filter::HasProtection
        | Filter::HasPartner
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
        | Filter::HasCumulativeUpkeep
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
        | Filter::Enchanted { .. }
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::EnchantedByAnother
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasTapAbility
        | Filter::HasRampage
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
        | Filter::LastCardDrawnThisTurn
        | Filter::TargetedByAbilityOf(_)
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::AttackingSameAs(_)
        | Filter::OneOf(_)
        | Filter::CreatedWithThis
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        | Filter::Targets { .. }
        | Filter::InZone(_) => false,
    }
}

/// Whether a permission may ask for `parts` beside the other costs of `spells`: spells told by what
/// they are, whatever the value of X, which is chosen once the cast has begun.
pub(super) fn paid_beside(spells: Filter, parts: &[CostPart]) -> bool {
    !parts.is_empty() && of_a_spell_whatever_x(spells)
}
