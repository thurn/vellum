//! Whether a rule change's filter made of other filters accepts a spell's face.
//!
//! Implements: none. Reads a spell's characteristics for a rule change's filter.

use super::Spelled;
use crate::card::{Face, Words};
use crate::filter::Filter;
use vellum_card::{CostKeyword, Players, Stat, StatValue, Subtype, Zone};

/// [`super::accepts`], for a filter made of others: out of line, as it calls itself. `words` are the
/// text changes on what says the filter.
#[allow(clippy::too_many_lines, reason = "one arm per filter")]
pub(super) fn accepts_composed(
    filter: Filter,
    face: &Face,
    spelled: Option<&Spelled>,
    x: u64,
    words: &Words,
) -> bool {
    let inner = |filter| accepts_composed(filter, face, spelled, x, words);
    let types = spelled.map_or(face.types, |c| c.types);
    let supertypes = spelled.map_or(face.supertypes, |c| c.supertypes);
    let has = |subtype: Subtype| match spelled {
        Some(c) => c.subtypes.contains(c.t.subtypes(), subtype),
        None => {
            face.subtypes.read(&Words::NONE).contains(subtype)
                || (subtype.card_type() == vellum_card::Types::CREATURE
                    && face.keywords.contains(vellum_card::Keywords::CHANGELING))
        }
    };
    let colors = || spelled.map_or_else(|| face.defined_colors(), |c| c.colors);
    let power =
        || (spelled.and_then(|c| c.power)).unwrap_or_else(|| face.power.map_or(0, i64::from));
    match filter {
        // The zone a spell is cast from is no characteristic of it: `spell_cost` reads it
        // beside the rest of the filter ([`Filter::for_each_cast_zone`]).
        Filter::Any
        | Filter::InZone(_)
        | Filter::Not(&Filter::InZone(Zone::Hand))
        | Filter::Owned(Players::EachPlayer) => true,
        Filter::Types(asked) => types.intersects(asked),
        // See CR 113.12: what the face prints. What effects give the spell is asked of it on
        // the stack, where the mana that reads this is spent.
        Filter::NoAbilities => vellum_kernel::filter::prints_no_abilities(face),
        // X is the card types to share one of (see CR 205.2b).
        Filter::SharesCardTypeWith(_) => u64::from(types.0) & x != 0,
        Filter::Supertypes(asked) => supertypes.intersects(asked),
        Filter::Historic => Filter::is_historic(types, supertypes, || has(Subtype::Saga)),
        Filter::SubtypeWord(word) => has(word.read(words)),
        Filter::CreatureTypeCountAtLeast(n) => match spelled {
            Some(c) => c.subtypes.has_creature_types(c.t.subtypes(), n),
            None => {
                Filter::prints_creature_types(n, face.subtypes.read(&Words::NONE), face.keywords)
            }
        },
        Filter::ColorWords(asked) => colors().intersects(asked.read(words)),
        Filter::Colorless => colors().is_empty(),
        // X is the colors of the spell the filter is part of (see CR 702.78a).
        Filter::SharesColorWithThis => u64::from(colors().0) & x != 0,
        Filter::Colored => !colors().is_empty(),
        // No rule change for spells asks what a draft noted, and this has no game to ask.
        Filter::ColorNotedInDraft(_)
        | Filter::CreatureTypeNotedInDraft(_)
        | Filter::NameNotedInDraft(_) => false,
        Filter::Multicolored => colors().is_multicolored(),
        Filter::ColorCount(n) => colors().0.count_ones() == u32::from(n),
        Filter::Not(filter) => !inner(*filter),
        Filter::All(filters) => filters.iter().all(|&filter| inner(filter)),
        Filter::AnyOf(filters) => filters.iter().any(|&filter| inner(filter)),
        // See CR 202.3e: "X is treated as the number chosen for it while the object is on
        // the stack." A caller evaluating a card outside the stack passes zero.
        Filter::Stat {
            stat: Stat::ManaValue,
            cmp,
            value: StatValue::Number(n),
        } => {
            let total = i64::try_from(face.cost.mana_value_with_x(x)).unwrap_or(i64::MAX);
            cmp.holds_wide(total, i64::from(n))
        }
        // "Creature spells you cast with power 4 or greater": the spell's power on the stack
        // ([`Spelled::power`]).
        Filter::Stat {
            stat: Stat::Power,
            cmp,
            value: StatValue::Number(n),
        } => cmp.holds_wide(power(), i64::from(n)),
        // "Each creature spell you cast with toughness greater than its power": both of them on
        // the stack ([`Spelled::toughness`]).
        Filter::Stat {
            stat: Stat::Toughness,
            cmp,
            value: StatValue::OwnPower,
        } => {
            let toughness = (spelled.and_then(|c| c.toughness))
                .unwrap_or_else(|| face.toughness.map_or(0, i64::from));
            cmp.holds_wide(toughness, power())
        }
        // See CR 107.3: the printed mana cost says {X}, whatever value X was given.
        Filter::ManaCostHasX => face.has_mana_cost && face.cost.x > 0,
        Filter::ManaCostHasColor(colors) => {
            vellum_kernel::filter::face_cost_has_color(face, colors.read(words))
        }
        Filter::HasPhyrexianMana => face.has_mana_cost && face.cost.phyrexian() > 0,
        Filter::ManaCostIs(costs) => face.has_mana_cost && costs.contains(&face.cost),
        Filter::Named(name) => face.name == name,
        Filter::NameFirstPrintedIn(set) => set.names.contains(&face.name),
        // "Creature spell with flying": a keyword the spell's own face has.
        Filter::Keywords(keywords) => face.keywords.matches(keywords),
        // "Permanent spells you cast that have an Adventure" (see CR 716.2a).
        Filter::HasAdventure => face.has_adventure,
        Filter::EnchantsCreature => face.enchants_creature(),
        // "A spell that has freerunning": printed, or given by a rule change in force.
        Filter::HasFreerunning => {
            face.prints_keyword(CostKeyword::Freerunning)
                || spelled.is_some_and(|c| c.given_freerunning)
        }
        // "Spells that have foretell": what the face prints, wherever it is cast from.
        Filter::HasForetell => crate::filter::prints_foretell(face),
        // "Creature spell you cast ... if it has mutate": what the face prints, whatever is paid.
        Filter::HasMutate => face.has_mutate(),
        Filter::HasCascade => face.has_cascade(),
        Filter::HasAwaken => face.has_awaken(),
        // "Spells that have a cycling ability": what the face prints, though it is activated only
        // from a hand (see CR 702.29a).
        Filter::HasCycling => crate::filter::prints_cycling(face),
        // "Face-down spells you cast": the face the spell is cast with says it (see CR 708.4).
        Filter::FaceDown => vellum_card::is_face_down_face(face),
        // What was paid says it, not the face: a spell that was not kicked has no [`Spelled`] for it.
        Filter::WasKicked => spelled.is_some_and(|c| c.kicked),
        // "Spells you cast but don't own": whether the caster owns the spell
        // ([`Spelled::owned_by_caster`]).
        Filter::OwnedByController => spelled.is_none_or(|c| c.owned_by_caster),
        Filter::DoubleFaced
        | Filter::Transformed
        | Filter::Whose(_)
        | Filter::Owned(_)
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
        | Filter::Tapped
        | Filter::Token
        | Filter::Nameless
        | Filter::Commander
        | Filter::Stat { .. }
        | Filter::HasWarp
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
        | Filter::Saddled
        | Filter::HasFlashback
        | Filter::HasDisguise
        | Filter::HasMadness
        | Filter::HasMorph
        | Filter::HasProtection
        | Filter::HasPartner
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::HasUnearth
        | Filter::HasLevelUp
        | Filter::HasModular
        | Filter::HasFading
        | Filter::HasCumulativeUpkeep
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
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesColorWithObjects(_)
        | Filter::SharesOneOf(..)
        | Filter::CouldBeTargetedBy(_)
        | Filter::LastCardDrawnThisTurn
        | Filter::TargetedByAbilityOf(_)
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasTapAbility
        | Filter::HasRampage
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::Targets { .. }
        | Filter::SameNameAs(_)
        | Filter::SameNameAsSplicedOnto(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::AttackingSameAs(_)
        | Filter::OneOf(_)
        | Filter::CreatedWithThis
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_) => {
            unreachable!("the card table refuses a filter that is not of a spell's own")
        }
    }
}
