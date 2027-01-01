//! Whether a permanent that a position starts with passes a filter, by what its card prints.

use vellum_card::words::Words;
use vellum_card::{
    CastingOption, CounterKind, Face, Filter, Players, Seat, Stat, StatValue, Types, Zone,
};
use vellum_scenario::{P0, P1, Permanent};

use crate::CARDS;

pub(crate) fn matches(
    filter: Filter,
    seat: Seat,
    printed: &impl Fn(Filter) -> Option<bool>,
) -> Option<bool> {
    match filter {
        Filter::All(parts) => combine(parts, seat, printed, false),
        Filter::AnyOf(parts) => combine(parts, seat, printed, true),
        Filter::Not(part) => matches(*part, seat, printed).map(|value| !value),
        Filter::Whose(players) | Filter::Owned(players) => match *players {
            Players::You | Players::YouAnd(Players::EachTeammate) => Some(seat == P0),
            Players::EachOpponent => Some(seat == P1),
            Players::EachPlayer => Some(true),
            Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::ClashOpponent
            | Players::RightOfController
            | Players::NextSeated(..)
            | Players::OneOfChosen
            | Players::OtherChosen
            | Players::WhoChose(_)
            | Players::ChosenForCost
            | Players::YouAndChosen
            | Players::YouAndThatPlayer
            | Players::YouAndDefendingPlayer
            | Players::YouAndAttacked
            | Players::Unable
            | Players::OpponentsUnable
            | Players::SacrificedThisWay
            | Players::AttackedThisTurn
            | Players::ControllerWhenBlockedBy { .. }
            | Players::LostLifeThisTurn
            | Players::TargetOrController(_)
            | Players::DamagedOpponents
            | Players::VotingWithYou(_)
            | Players::YouAnd(_)
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::HighestRollers
            | Players::WithNumber(_)
            | Players::DidntDiscard(_)
            | Players::DidntDiscardCount { .. }
            | Players::DealtCombatDamageByThisThisTurn
            | Players::AttackedByThisTurn(_)
            | Players::OpponentsWhoAttackedYou
            | Players::OpponentsWho(_)
            | Players::OpponentsControllingMore(_)
            | Players::ControllingMostPermanents
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::ModeChooser
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::NotedInDraft(_)
            | Players::LeastLife
            | Players::EachTeammate
            | Players::Who(..)
            | Players::EachOther(_)
            | Players::ControllerOf(_)
            | Players::OpponentsOfController(_)
            | Players::OwnerOf(_)
            | Players::Target(_)
            | Players::YouAndTarget(_) => None,
        },
        part => printed(part),
    }
}

fn combine(
    parts: &[Filter],
    seat: Seat,
    printed: &impl Fn(Filter) -> Option<bool>,
    decisive: bool,
) -> Option<bool> {
    let mut known = true;
    for &part in parts {
        match matches(part, seat, printed) {
            Some(value) if value == decisive => return Some(decisive),
            Some(_) => {}
            None => known = false,
        }
    }
    known.then_some(!decisive)
}

/// Starting objects have no text changes or X in a resolving ability. The board
/// fixtures do not start with a stolen card or an object already attached.
pub(crate) fn printed(
    filter: Filter,
    permanent: Permanent,
    face: &Face,
    zone: Zone,
) -> Option<bool> {
    Some(match filter {
        // A permanent a position starts with is paired with nothing and owned by its controller.
        // A card that a player starts with is one, on the stack as well.
        Filter::Any
        | Filter::Unpaired
        | Filter::OwnedByController
        | Filter::RepresentedByCard => true,
        Filter::Types(types) => face.types.intersects(types),
        Filter::Supertypes(types) => face.supertypes.intersects(types),
        Filter::Historic => Filter::is_historic(face.types, face.supertypes, || {
            face.subtypes.read(&Words::NONE).contains(vellum_card::Subtype::Saga)
        }),
        Filter::SubtypeWord(word) => {
            face.subtypes
                .read(&Words::NONE)
                .contains(word.read(&Words::NONE))
                || (face.keywords.contains(vellum_card::Keywords::CHANGELING)
                    && word.read(&Words::NONE).card_type() == Types::CREATURE)
        }
        Filter::ColorWords(words) => face.defined_colors().intersects(words.read(&Words::NONE)),
        Filter::Colorless => face.defined_colors().is_empty(),
        // A colored partner may be of a color a draft notes.
        Filter::Colored | Filter::ColorNotedInDraft(_) => !face.defined_colors().is_empty(),
        // A creature partner may have a type a draft notes.
        Filter::CreatureTypeNotedInDraft(_) => face.types.intersects(Types::CREATURE),
        Filter::CreatureTypeCountAtLeast(n) => {
            Filter::prints_creature_types(n, face.subtypes.read(&Words::NONE), face.keywords)
        }
        Filter::Multicolored => face.defined_colors().is_multicolored(),
        Filter::ColorCount(n) => face.defined_colors().0.count_ones() == u32::from(n),
        Filter::Tapped => permanent.tapped,
        Filter::Attacking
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
        // A position starts with no permission to cast an exiled card.
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::Goaded
        | Filter::Renowned
        | Filter::Stickered(_)
        | Filter::Suspected
        | Filter::Prepared
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::Saddled
        | Filter::HasDisguise
        | Filter::HasMorph | Filter::HasProtection | Filter::HasPartner
        | Filter::HasUnearth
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
        | Filter::EnchantedByAnother
        | Filter::EnchantedByYou
        // A permanent a position starts with is no spell.
        | Filter::Targets { .. }
        | Filter::Commander => false,
        Filter::Token => permanent.token,
        // A conditional flashback in a graveyard depends on the rest of the position.
        Filter::HasFlashback if face.cast_condition_of_flashback && zone == Zone::Graveyard => {
            return None;
        }
        Filter::HasFlashback if face.cast_condition_of_flashback => false,
        Filter::HasFlashback => face.casting.iter().any(|option| {
            matches!(
                option,
                CastingOption::Flashback { .. } | CastingOption::FlashbackMinX { .. }
            )
        }),
        Filter::HasForetell => face.abilities.iter().any(vellum_card::Ability::is_foretell),
        Filter::HasWarp => face
            .casting
            .iter()
            .any(|option| matches!(option, CastingOption::Warp { .. })),
        Filter::HasFreerunning => face.prints_keyword(vellum_card::CostKeyword::Freerunning),
        Filter::HasAdventure => face.has_adventure,
        Filter::EnchantsCreature => face.enchants_creature(),
        Filter::DoubleFaced => {
            !permanent.token
                && CARDS
                    .get(permanent.card)
                    .is_some_and(|card| card.shape.is_double_faced())
        }
        Filter::Named(name) => face.name == name,
        Filter::NameFirstPrintedIn(set) => set.names.contains(&face.name),
        Filter::Stat {
            stat,
            cmp,
            value: value @ (StatValue::Number(_) | StatValue::Odd | StatValue::Even),
        } => {
            let change = permanent.counters.filter(|_| zone == Zone::Battlefield).map_or(
                0,
                |counters| match counters.kind {
                    CounterKind::PlusOne => i64::from(counters.count),
                    CounterKind::MinusOne => -i64::from(counters.count),
                    _ => 0,
                },
            );
            match stat {
                Stat::ManaValue => Some(i64::from(face.cost.mana_value())),
                Stat::Power => face.power.map(|power| i64::from(power) + change),
                Stat::BasePower => face.power.map(i64::from),
                Stat::BaseToughness => face.toughness.map(i64::from),
                Stat::Toughness => face.toughness.map(|toughness| i64::from(toughness) + change),
                Stat::PowerPlusToughness => (face.power.zip(face.toughness))
                    .map(|(power, toughness)| i64::from(power) + i64::from(toughness) + 2 * change),
                Stat::PowerParity => face
                    .power
                    .map(|power| (i64::from(power) + change).rem_euclid(2)),
            }
            .is_some_and(|have| match value {
                StatValue::Number(n) => cmp.holds_wide(have, i64::from(n)),
                _ => vellum_kernel::filter::parity_holds(have, cmp, value),
            })
        }
        Filter::ManaCostIs(costs) => face.has_mana_cost && costs.contains(&face.cost),
        Filter::ManaCostHasX => face.has_mana_cost && face.cost.x > 0,
        Filter::ManaCostHasColor(colors) => {
            vellum_kernel::filter::face_cost_has_color(face, colors.read(&Words::NONE))
        }
        Filter::HasPhyrexianMana => face.has_mana_cost && face.cost.phyrexian() > 0,
        Filter::InZone(expected) => zone == expected,
        Filter::Keywords(keywords) => face.keywords.contains(keywords),
        Filter::WithToxic => vellum_kernel::filter::prints_toxic(face),
        Filter::NoAbilities => vellum_kernel::filter::prints_no_abilities(face),
        Filter::HasActivatedAbility => vellum_kernel::filter::prints_activated_ability(face),
        Filter::HasNonManaActivatedAbility => {
            vellum_kernel::filter::prints_non_mana_activated_ability(face)
        }
        Filter::HasTapAbility => vellum_kernel::filter::prints_tap_ability(face),
        Filter::HasRampage => vellum_kernel::filter::prints_rampage(face),
        Filter::HasManaAbility => vellum_kernel::filter::prints_mana_ability(face),
        Filter::CouldProduceColorless => vellum_kernel::filter::prints_colorless_mana(face),
        Filter::HasDisturb => face.has_disturb(),
        Filter::HasEmbalm => face.has_embalm(),
        Filter::HasEternalize => face.has_eternalize(),
        Filter::HasKicker => vellum_kernel::filter::prints_kicker(face),
        Filter::HasMutate => face.has_mutate(),
        Filter::HasCascade => face.has_cascade(),
        Filter::HasMadness => face.has_madness(),
        Filter::HasAwaken => face.has_awaken(),
        Filter::HasCycling => vellum_kernel::filter::prints_cycling(face),
        Filter::HasLevelUp => vellum_kernel::filter::prints_level_up(face),
        Filter::HasModular => vellum_kernel::filter::prints_modular(face),
        Filter::HasFading => vellum_kernel::filter::prints_counter_keyword(face, vellum_card::CounterKeyword::Fading),
        Filter::HasCumulativeUpkeep => vellum_kernel::filter::prints_cumulative_upkeep(face),
        Filter::HasSuspend => face.abilities.iter().any(vellum_card::Ability::is_suspend_trigger),
        Filter::CommanderKeyword(keyword) => {
            vellum_kernel::filter::prints_commander_keyword(face, *keyword)
        }
        // Another object's colors, the spell's, or the other creatures of its controller.
        Filter::Stat { .. }
        | Filter::Greatest(..)
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::ControllerControls(_)
        | Filter::GreatestOfController(..)
        | Filter::GreatestAmong(..) | Filter::ControllerHasAtMost(..)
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
        | Filter::OneOf(_) | Filter::CreatedWithThis
        | Filter::SharesColorWithThis
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        | Filter::SharesCreatureTypeWithThis
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::Not(_)
        | Filter::All(_)
        // A position notes no names, so whether a partner has one is unknown.
        | Filter::NameNotedInDraft(_)
        | Filter::AnyOf(_) => return None,
    })
}
