//! Which cards may compare a characteristic with an amount: only where a reader evaluates it.
//!
//! Implements: none. Checks card definitions.

use core::cell::Cell;

use vellum_card::{Ability, Behavior, CardDef, Comparison, Effect, Governed, Objects, StatValue};

#[cfg(doc)]
use super::Evaluate;
use super::Filter;

/// Whether every comparison "equal to" an amount ([`equals_amount`]) on `def` appears as a single
/// direct term of a cast trigger's subject filter, of the filter of a search, of the set a
/// "destroy each", "each [permanent] gains", "return to their owners' hands" or "discards all
/// cards" instruction names or a player chooses from, or of the kind of spell an offer to cast a
/// card names, or is the spells that an effect stops players casting
/// ([`Filter::is_mana_value_of_that_spell`]), whose number is kept as the effect begins. Only the
/// cast-trigger matcher, the search instructions, the offer of a cast and the resolution's reading
/// of a set evaluate its amount; everywhere else [`Evaluate::matches_x`] would silently compare
/// against `x` (usually 0).
pub(crate) fn reads_mana_value_of(def: &CardDef) -> bool {
    let mut total = 0usize;
    def.filters(&mut |filter| {
        if equals_amount(filter) {
            total += 1;
        }
    });
    if total == 0 {
        return true;
    }
    let mut allowed = 0usize;
    for face in def.faces {
        for ability in face.abilities.iter().chain(face.grants) {
            allowed += instructions_for_amount(ability);
            allowed += stops_that_mana_value(ability);
            allowed += (ability.targets().iter())
                .map(|spec| direct_equals_amount(&spec.filter))
                .sum::<usize>();
            let Some(trigger) = ability.trigger() else {
                continue;
            };
            if !trigger.event.is_cast() {
                continue;
            }
            if let vellum_card::Subject::A(filter) | vellum_card::Subject::Another(filter) =
                trigger.subject
            {
                let count = direct_equals_amount(&filter);
                if count > 1 {
                    return false;
                }
                allowed += count;
            }
        }
    }
    allowed == total
}

/// How many rule changes of `ability` stop players casting spells "with the same mana value as that
/// spell".
fn stops_that_mana_value(ability: &Ability) -> usize {
    let mut found = 0;
    let counted: Result<(), core::convert::Infallible> = ability.try_for_each_rule(|rule| {
        if let Governed::CastSpells(filter) = rule.what
            && filter.is_mana_value_of_that_spell()
        {
            found += 1;
        }
        Ok(())
    });
    counted.map_or(0, |()| found)
}

/// How many comparisons "equal to" an amount are terms of what the searches of `ability` find,
/// as "an artifact card with mana value equal to 1 plus the sacrificed artifact's mana value",
/// or of the permanents it destroys, as "each nonland permanent with mana value equal to the
/// number of oil counters" on its source, or of the permanents it changes, as "each creature you
/// control with power equal to the amount of {E} paid this way", or of the spells it lets a player
/// cast, as "a permanent spell from your hand with mana value equal to 1 plus the greatest mana
/// value among other permanents you control", or of the objects it has a player choose among, as "the creature card
/// in your graveyard with the greatest power", or of the cards it has a player discard, as "all cards
/// with that spell's mana value", or of the card a player reveals until, as "a card with mana value
/// equal to 1 plus the exiled spell's mana value".
fn instructions_for_amount(ability: &Ability) -> usize {
    let found = Cell::new(0);
    let count = |effect: &Effect| {
        effect.any(&|instruction| {
            if let Effect::Search { filter, .. }
            | Effect::SearchZones { filter, .. }
            | Effect::RevealUntil { filter, .. }
            | Effect::Destroy {
                objects: Objects::All { filter, .. },
                ..
            }
            | Effect::DiscardCards(Objects::InZoneOf { filter, .. })
            | Effect::Modify {
                objects: Objects::All { filter, .. },
                ..
            }
            | Effect::Choose {
                among: Objects::InZoneOf { filter, .. } | Objects::All { filter, .. },
                ..
            } = instruction
            {
                found.set(found.get() + direct_equals_amount(filter));
            }
            if let Effect::ReturnToHand(objects) = instruction {
                found.set(found.get() + returned_equals_amount(objects));
            }
            if let Effect::MayCast { terms, .. } = instruction
                && let Some(kind) = terms.spell
            {
                found.set(found.get() + direct_equals_amount(kind));
            }
            // A started attack or block restriction keeps one amount as it begins (`RuleBy`).
            if let Effect::ChangeRule { rule, .. } = instruction
                && matches!(rule.what, Governed::Attack(_) | Governed::Block(_))
                && let Some(filter) = rule.what.started_group()
            {
                let count = direct_equals_amount(&filter);
                if count <= 1 {
                    found.set(found.get() + count);
                }
            }
            false
        });
    };
    if let Behavior::Data(effect) = ability.body() {
        count(effect);
    }
    if let Some(modal) = ability.modes() {
        modal.shared.into_iter().for_each(count);
        modal.modes.iter().for_each(|mode| count(mode.effect));
    }
    found.get()
}

/// The comparisons "equal to" an amount in the sets a "return to their owners' hands" instruction
/// names, alone or joined to a target, as "target nonland permanent and each other nonland
/// permanent with the same mana value as that permanent".
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "only these shapes hold such a set"
)]
fn returned_equals_amount(objects: &Objects) -> usize {
    match objects {
        Objects::All { filter, .. } => direct_equals_amount(filter),
        Objects::Other(inner) => returned_equals_amount(inner),
        Objects::And(first, second) => {
            returned_equals_amount(first) + returned_equals_amount(second)
        }
        _ => 0,
    }
}

/// Whether `filter` is itself a comparison "equal to" an amount ([`StatValue::Amount`]), as
/// Chalice of the Void's cast trigger says, which only the cast-trigger matcher, a search, a
/// reveal of a library until a card is found, an offer to cast a card, a destroyed, changed or
/// returned set and a choice among objects evaluate.
const fn equals_amount(filter: &Filter) -> bool {
    matches!(
        filter,
        Filter::Stat {
            cmp: Comparison::Equal,
            value: StatValue::Amount(_),
            ..
        }
    )
}

/// How many [`Filter::Stat`] terms "equal to" an amount ([`equals_amount`]) appear directly in `filter`'s boolean structure,
/// without descending into an amount or object expression inside it.
#[allow(clippy::too_many_lines, reason = "one arm per filter")]
fn direct_equals_amount(filter: &Filter) -> usize {
    match filter {
        Filter::Stat { .. } => usize::from(equals_amount(filter)),
        Filter::Not(inner) => direct_equals_amount(inner),
        Filter::All(filters) | Filter::AnyOf(filters) => {
            filters.iter().map(direct_equals_amount).sum()
        }
        Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::Historic
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::Colored
        | Filter::ColorNotedInDraft(_)
        | Filter::CreatureTypeNotedInDraft(_)
        | Filter::CreatureTypeCountAtLeast(_)
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Tapped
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
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        | Filter::NameFirstPrintedIn(_)
        | Filter::Named(_)
        | Filter::NameNotedInDraft(_)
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
        | Filter::Stickered(_)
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
        | Filter::HasRampage
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::Targets { .. }
        | Filter::InZone(_) => 0,
    }
}
