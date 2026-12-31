//! Which filters the layers can read of a permanent while they apply.
//!
//! Implements: none. Checks whether the engine supports the filter of a static ability.

use super::Settled;
use super::attached::attached_to_a;
use super::mentions::affected_mentions;
use vellum_card::{Comparison, Filter, LayerSpec, Objects, PastFact, Stat, StatValue};

/// Whether the layers can read `filter` of a permanent as they apply: it asks what the layers before
/// have settled (its characteristics, its controller) or what none changes (whether it is tapped, its
/// mana value). A static ability has no X to compare a mana value with. Only an effect that begins in
/// layer 6 or after it reads a permanent's keywords ([`Settled`]).
pub fn read_by_the_layers(filter: Filter) -> bool {
    read_when(filter, Settled::Some)
}

/// Whether the effect of `spec` is on the permanents with a mana ability: "each creature you control
/// with a mana ability gets +2/+2". Which those are is settled once layer 6 has applied, and the
/// layers then make every ability readable ([`crate::derive::Rederive::settle_abilities`]).
pub(crate) fn reads_mana_abilities(spec: &LayerSpec) -> bool {
    affected_mentions(spec, mentions_mana_ability)
}

/// Whether some part of `filter` asks for a mana ability.
fn mentions_mana_ability(filter: Filter) -> bool {
    let mut found = false;
    filter.walk(&mut |node| {
        found |= matches!(node, vellum_card::Node::Filter(Filter::HasManaAbility));
    });
    found
}

/// [`read_by_the_layers`] for an effect that finds its set once `settled` is final.
#[allow(clippy::too_many_lines, reason = "one arm per filter")]
pub(super) fn read_when(filter: Filter, settled: Settled) -> bool {
    match filter {
        // Layer 6 has given and taken every ability before layer 7 ([`reads_mana_abilities`]).
        Filter::NoAbilities | Filter::HasManaAbility => {
            matches!(settled, Settled::Keywords | Settled::BasePt)
        }
        Filter::Keywords(_) | Filter::WithToxic => settled != Settled::Some,
        Filter::Stat {
            stat: Stat::BasePower | Stat::BaseToughness,
            value: StatValue::Number(_),
            ..
        } => settled == Settled::BasePt,
        Filter::Any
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
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Tapped
        | Filter::WithCounter(_)
        | Filter::CountersAtLeast(..)
        // An attachment's change marks the layers' results stale (`State::attach_to` and
        // `State::unattach`), and a counter's change is an input ([`Inputs::ANY_COUNTERS`]).
        | Filter::HasFlashback
        | Filter::HasFreerunning
        | Filter::HasForetell
        | Filter::Modal
        // Which card a permanent is a copy of is settled in layer 1, and whether its own card is
        // double-faced never changes.
        | Filter::HasAdventure
        | Filter::EnchantsCreature
        | Filter::DoubleFaced
        | Filter::Modified
        | Filter::Equipped
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::Token
        | Filter::Commander
        | Filter::NameFirstPrintedIn(_)
        | Filter::Named(_) | Filter::NameNotedInDraft(_)
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::ManaCostHasColor(_)
        | Filter::HasPhyrexianMana
        | Filter::Stat {
            stat: Stat::ManaValue,
            cmp: Comparison::AtMost | Comparison::AtLeast | Comparison::Equal,
            value: StatValue::Number(_),
        }
        | Filter::Greatest(Stat::ManaValue, _)
        | Filter::SharesMostCommonColor
        // What a permanent is attached to, which no layer changes, and the source's host.
        | Filter::AttachedTo(Objects::AttachedTo | Objects::This)
        | Filter::SharesColorWithObjects(Objects::AttachedTo)
        | Filter::SharesCreatureTypeWithObjects(Objects::AttachedTo)
        // A creature that becomes a blocker marks the results stale as an attacker does.
        | Filter::InCombatWith(_, Objects::This | Objects::AttachedTo)
        // So does a creature that becomes blocked, or the end of blocks ([`Inputs::BLOCKS`]).
        | Filter::Unblocked
        // A creature that blocks marks them stale with the attacker it blocks.
        | Filter::Blocking
        // A Ring-bearer's memo is a layer input, and its controller is layer 2's.
        | Filter::RingBearer(_)
        // A creature that becomes an attacking creature or stops being one marks the results
        // stale while a permanent's ability asks ([`Inputs::ATTACKERS`]), and so does a change of
        // the player it attacks.
        | Filter::Attacking
        // A permanent's entry marks the results stale, and so does the beginning of a turn while
        // a permanent's ability asks ([`Inputs::TURN`]).
        | Filter::EnteredThisTurn
        | Filter::CameUnderControlThisTurn
        // So do the declaration of an attacker ([`crate::State::track`]) and that beginning.
        | Filter::AttackedThisTurn
        // Which turn was a player's last changes only as a turn begins.
        | Filter::Past(
            PastFact::AttackedDuringYourLastTurn | PastFact::AttackedDuringControllersLastTurn,
        )
        // So does a counter put on a permanent ([`crate::State::note_counter_put`]).
        | Filter::PutPlusOneCounterOnThisTurn
        | Filter::PutCounterOnThisTurn
        | Filter::AttackingPlayer(_)
        // Turning a permanent face up or face down marks the results stale (see CR 110.5).
        | Filter::FaceDown
        // Transforming a permanent marks them stale too (`State::transform_permanent`).
        | Filter::Transformed
        | Filter::Nameless
        // The mark of a permanent that has dealt damage marks the results stale as it is made
        // ([`crate::memos::ObjectMarks::LAYER_INPUTS`]).
        | Filter::HasDealtDamage
        | Filter::HasDealtCombatDamage
        // No layer moves a sticker, and putting one on an object marks the results stale
        // (`State::put_sticker`), as its object's moves do.
        | Filter::Stickered(_)
        | Filter::InZone(_) => true,
        Filter::Chosen(kind) if crate::chosen::layers_read(kind) => true,
        // "Attached to a creature": the host's characteristics are results of the same layers.
        Filter::AttachedTo(_) if let Some(host) = attached_to_a(filter) => {
            read_when(host, settled)
        }
        // The layers have no resolution X input. Reading power in earlier layers requires dependency ordering
        // because layer 7 writes power.
        | Filter::Stat { .. }
        | Filter::HasDisguise | Filter::HasMadness | Filter::HasMorph | Filter::HasProtection | Filter::HasPartner | Filter::HasTapAbility | Filter::HasRampage | Filter::RepresentedByCard
        // Read only of what an ability affects (`affected::read_beside_this`).
        | Filter::SharesColorWithLibraryTop
        | Filter::SharesColorWithLastSpellCast
        | Filter::SharesColorWithActivationMana
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasCascade
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::HasCycling
        | Filter::HasUnearth | Filter::HasLevelUp | Filter::HasModular | Filter::HasFading | Filter::HasCumulativeUpkeep | Filter::HasSuspend | Filter::CommanderKeyword(_)
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::CouldProduceColorless
        | Filter::HasWarp
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::Goaded | Filter::Renowned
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
        | Filter::CastFrom(_)
        | Filter::Unpaired
        | Filter::Saddled
        | Filter::CrewedByThisThisTurn
        | Filter::BandedWithThis
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::CrewedThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::EnchantedByAnother
        | Filter::SharesCreatureTypeWithThis
        | Filter::Targets { .. }
        | Filter::SharesColorWithThis
        | Filter::SameNameAs(_) | Filter::SameNameAsSplicedOnto(_)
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
        | Filter::OneOf(_) | Filter::CreatedWithThis
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        // Who controls an attacked planeswalker or protects a battle is no input of the layers.
        | Filter::ProtectedBy(_)
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayerOrPlaneswalkers(_)
        | Filter::AttackingAlone
        | Filter::AttackingAnotherPlayerThan(_)
        | Filter::Blocked
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::ExiledWithCardsNamed(_)
        | Filter::GraveArrival(_)
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::CastThisTurnByYou
        | Filter::PaidWithManaFrom(_)
        | Filter::SpellCastOrdinalThisTurn(_)
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::AttackedYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredSinceYourLastTurnEnded
        | Filter::EnteredUnderYouThisTurn
        | Filter::AttackedThisCombat
        | Filter::EnlistedThisCombat
        | Filter::TurnedUpThisTurn
        | Filter::Past(_)
        | Filter::ActivatedThisTurn
        | Filter::CouldHaveAttackedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep => false,
        Filter::Not(filter) | Filter::EquippedWith(filter) | Filter::ControllerControls(filter) | Filter::ControllerHasAtMost(_, filter) => read_when(*filter, settled),
        Filter::All(filters) | Filter::AnyOf(filters) => {
            filters.iter().all(|&filter| read_when(filter, settled))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::applied;
    use vellum_card::{
        Amount, Filter, Keywords, LayerSpec, Modification, Objects, Players, Subtype, Types, Zone,
    };

    #[test]
    fn disjunction_of_exclusions_under_mana_value_threshold_is_applied() {
        const AFFECTED: Objects = Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Not(&Filter::Subtype(Subtype::Equipment)),
                    ]),
                    Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Not(&Filter::Subtype(Subtype::Aura)),
                    ]),
                ]),
                Filter::Whose(&Players::You),
                vellum_card::prelude::mana_value_at_least(4),
            ]),
        };
        const MODS: &[Modification] = &[
            Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
            Modification::AddTypes(Types::CREATURE),
            Modification::AddSubtype(Subtype::Elemental),
            Modification::AddKeywords(Keywords::INDESTRUCTIBLE.union(Keywords::HASTE)),
        ];
        let spec = LayerSpec {
            affected: AFFECTED,
            condition: None,
            modifications: MODS,
        };
        assert_eq!(applied(&spec), Ok(()));
    }
}
