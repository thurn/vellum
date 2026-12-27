//! Which spells restricted mana may be spent on, by the filter of its restriction.
//!
//! Implements: none. The module above declares the rules of restricted mana.

use vellum_card::Filter;
use vellum_kernel::chosen::ChosenValue;

use crate::card::{Face, FaceIx};
use crate::continuous::rule_change::{self, Spelled};
use crate::layout::Small;
use crate::table::GameTable;

/// Whether mana under a restriction to the spells `filter` accepts may pay for a spell cast as
/// `spell`, before the mana is known: a part that reads the value the mana's source chose
/// ([`Filter::Chosen`]) may pass, as each source of such mana chose its own. The payment
/// reads that value of each mana it spends ([`super::Paying::accepts`]).
#[allow(
    clippy::too_many_lines,
    reason = "one exhaustive match, a line per filter"
)]
pub(crate) fn may_pay_for(filter: Filter, spell: &Face, spelled: Option<&Spelled>) -> bool {
    let may = |f: Filter| may_pay_for(f, spell, spelled);
    if !filter.reads_chosen() {
        return rule_change::accepts_spelled(filter, spell, spelled, 0);
    }
    match filter {
        Filter::Chosen(_) | Filter::Not(_) => true,
        Filter::All(fs) => fs.iter().all(|&f| may(f)),
        Filter::AnyOf(fs) => fs.iter().any(|&f| may(f)),
        other @ (Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::Historic
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::Colored
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Tapped
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayer(_)
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::SpellCastOrdinalThisTurn(_)
        | Filter::HasDealtDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredUnderYouThisTurn
        | Filter::AttackedThisCombat
        | Filter::ActivatedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedThisTurn
        | Filter::WithCounter(_)
        | Filter::Token
        | Filter::Commander
        | Filter::Named(_)
        | Filter::SameNameAs(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::CouldBeTargetedBy(_)
        | Filter::CouldEnchant(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::OneOf(_)
        | Filter::ChosenNumberIs(_)
        | Filter::Stat { .. }
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::Keywords(_)
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Renowned
        | Filter::Suspected
        | Filter::GreatestOfController(..)
        | Filter::LeastOfController(..)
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
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::HasCycling
        | Filter::HasUnearth
        | Filter::HasAdventure
        | Filter::DoubleFaced
        | Filter::Modal
        | Filter::CastFromOwnersHand
        | Filter::CrewedByThisThisTurn
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::EquippedWith(_)
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::Targets { .. }
        | Filter::InZone(_)) => rule_change::accepts_spelled(other, spell, spelled, 0),
    }
}

/// Whether the spell of `card` cast as `face` passes `filter`, which reads the value numbered
/// `chosen` ([`ChosenValue::number`]) that the mana's source had chosen as it made the mana:
/// Cavern of Souls' "creature spell of the chosen type" (see [CR 106.6]): "Some spells or
/// abilities that produce mana restrict how that mana can be spent". A changeling is every
/// creature type. The spell's own characteristics are read, as any restriction reads them.
///
/// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
#[cold]
#[inline(never)]
#[allow(
    clippy::too_many_lines,
    reason = "one exhaustive match, a line per filter"
)]
pub(super) fn spell_has_chosen(
    t: &GameTable,
    filter: Filter,
    card: impl crate::ids::CardId,
    face: FaceIx,
    spell: &Face,
    spelled: Option<&Spelled>,
    chosen: u8,
) -> bool {
    let passes = |f: Filter| spell_has_chosen(t, f, card, face, spell, spelled, chosen);
    match filter {
        Filter::Chosen(kind) => ChosenValue::<Small>::of_number(kind, chosen).is_some_and(|v| {
            v.is_of(
                t,
                spelled.map_or(spell.types, |c| c.types),
                spell.defined_colors(),
                spelled.map_or_else(|| t.face_subtypes(card, face), |c| c.subtypes),
            )
        }),
        Filter::Not(f) => !passes(*f),
        Filter::All(fs) => fs.iter().all(|&f| passes(f)),
        Filter::AnyOf(fs) => fs.iter().any(|&f| passes(f)),
        other @ (Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::Historic
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::Colored
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Tapped
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayer(_)
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::SpellCastOrdinalThisTurn(_)
        | Filter::HasDealtDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredUnderYouThisTurn
        | Filter::AttackedThisCombat
        | Filter::ActivatedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedThisTurn
        | Filter::WithCounter(_)
        | Filter::Token
        | Filter::Commander
        | Filter::Named(_)
        | Filter::SameNameAs(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::CouldBeTargetedBy(_)
        | Filter::CouldEnchant(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::OneOf(_)
        | Filter::ChosenNumberIs(_)
        | Filter::Stat { .. }
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::Keywords(_)
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Renowned
        | Filter::Suspected
        | Filter::GreatestOfController(..)
        | Filter::LeastOfController(..)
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
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::HasCycling
        | Filter::HasUnearth
        | Filter::HasAdventure
        | Filter::DoubleFaced
        | Filter::Modal
        | Filter::CastFromOwnersHand
        | Filter::CrewedByThisThisTurn
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::EquippedWith(_)
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::Targets { .. }
        | Filter::InZone(_)) => rule_change::accepts_spelled(other, spell, spelled, 0),
    }
}
