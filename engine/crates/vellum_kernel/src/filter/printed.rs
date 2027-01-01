//! Reading a [`Filter`] against the printed characteristics of a card alone, for a card outside
//! the game or the face of a card that a player would cast.
//!
//! Implements: none. The parent module evaluates the same filters against a game state.

use vellum_card::{
    CardDef, Colors, CostKeyword, Face, FaceIx, Filter, Keywords, Stat, Types, Words,
};

use super::combined::{self, on_either};
use super::mana_cost::either_cost_has_color;
use super::{
    activated, is_for_without_teams, no_abilities, own_abilities, parity_holds,
    prints_commander_keyword, prints_counter_keyword, prints_cumulative_upkeep, prints_cycling,
    prints_foretell, prints_kicker, prints_level_up, prints_modular, prints_toxic, stat_value,
};
use crate::ids::Seat;
use crate::protection::is_on_the_face;
use vellum_card::Modification;

/// Tests a card that a wish could bring in. No zone effects or status apply here
/// (see [CR 400.11c]). A split card has the combined printed characteristics of both
/// halves (see [CR 709.4]), while a double-faced card has its front face (see [CR 712.6a]).
///
/// [CR 400.11c]: https://yawgatog.com/resources/magic-rules/#R40011c
/// [CR 709.4]: https://yawgatog.com/resources/magic-rules/#R7094
/// [CR 712.6a]: https://yawgatog.com/resources/magic-rules/#R7126a
pub fn matches_outside(
    filter: &Filter,
    card: &CardDef,
    owner: Seat,
    words: &Words,
    x: u32,
) -> bool {
    let back = card.shape.is_split().then(|| card.face(FaceIx::BACK));
    let double_faced = card.shape.is_double_faced();
    matches_printed(filter, card.front(), back, double_faced, owner, words, x, 0)
}

/// Tests the face of a card that a player would cast, with `x_paid` as the value of X in its
/// mana cost, as a permission to cast "a spell with mana value 2 or less" reads it. Only the
/// printed characteristics of that face count: no effect or status applies.
pub fn matches_cast_face(
    filter: &Filter,
    face: &Face,
    owner: Seat,
    words: &Words,
    x_paid: u8,
) -> bool {
    matches_printed(filter, face, None, false, owner, words, 0, x_paid)
}

/// [`matches_cast_face`] for a filter of a permanent's permission that compares with an amount of
/// that permanent, as "mana value less than or equal to the number of quest counters on" it: the
/// reader has counted it, `amount`.
pub fn matches_cast_face_counting(
    filter: &Filter,
    face: &Face,
    owner: Seat,
    words: &Words,
    x_paid: u8,
    amount: u32,
) -> bool {
    matches_printed(filter, face, None, false, owner, words, amount, x_paid)
}

/// Tests printed characteristics: of `front`, joined with those of `back` where both halves
/// of a split card count. `double_faced` says whether a card read outside the game is, which no
/// face says: a face read on its own is not. `x` is the value a filter's X reads, and `x_paid` the value of X in
/// the mana cost.
#[allow(clippy::too_many_arguments)]
fn matches_printed(
    filter: &Filter,
    front: &Face,
    back: Option<&Face>,
    double_faced: bool,
    owner: Seat,
    words: &Words,
    x: u32,
    x_paid: u8,
) -> bool {
    let mana_value = || {
        front
            .cost
            .mana_value_with_x(u64::from(x_paid))
            .saturating_add(back.map_or(0, |f| f.cost.mana_value_with_x(0)))
    };
    let keywords = || {
        front
            .keywords
            .union(back.map_or(Keywords::NONE, |f| f.keywords))
    };
    let printed_colors =
        || keywords().define_colors(front.colors.union(back.map_or(Colors::NONE, |f| f.colors)));
    let passes = |subfilter: &Filter| {
        matches_printed(
            subfilter,
            front,
            back,
            double_faced,
            owner,
            words,
            x,
            x_paid,
        )
    };
    match *filter {
        // A card read on its own has no controller but its owner.
        Filter::Any | Filter::OwnedByController => true,
        Filter::Types(types) => {
            front.types.intersects(types) || back.is_some_and(|f| f.types.intersects(types))
        }
        Filter::Supertypes(types) => {
            front.supertypes.intersects(types)
                || back.is_some_and(|f| f.supertypes.intersects(types))
        }
        Filter::SubtypeWord(word) => {
            let subtype = word.read(words);
            front.subtypes.read(&Words::NONE).contains(subtype)
                || back.is_some_and(|f| f.subtypes.read(&Words::NONE).contains(subtype))
        }
        Filter::CreatureTypeCountAtLeast(n) => {
            let subtypes = front.subtypes.read(&Words::NONE);
            let subtypes = back.map_or(subtypes, |f| subtypes.union(f.subtypes.read(&Words::NONE)));
            Filter::prints_creature_types(n, subtypes, keywords())
        }
        Filter::Keywords(wanted) => keywords().matches(wanted),
        Filter::ColorWords(colors) => {
            let colors = colors.read(words);
            printed_colors().intersects(colors)
        }
        Filter::Colorless | Filter::Colored => {
            printed_colors().is_empty() == matches!(filter, Filter::Colorless)
        }
        Filter::Multicolored => {
            printed_colors().is_multicolored()
        }
        Filter::ColorCount(n) => {
            printed_colors().0.count_ones() == u32::from(n)
        }
        // X is the colors of the spell the filter is part of (see CR 702.78a).
        Filter::SharesColorWithThis => {
            u32::from(printed_colors().0) & x != 0
        }
        // X is the card types to share one of (see CR 205.2b).
        Filter::SharesCardTypeWith(_) => {
            let types = front.types.union(back.map_or(Types::NONE, |f| f.types));
            u32::from(types.0) & x != 0
        }
        Filter::Whose(players) | Filter::Owned(players) => {
            // The owner is asked about their own card, so no teammate comes into it.
            is_for_without_teams(players, owner, owner)
        }
        Filter::Stat { stat, cmp, value } => {
            let have = match stat {
                Stat::ManaValue => i64::try_from(mana_value()).unwrap_or(i64::MAX),
                Stat::Power | Stat::BasePower => i64::from(front.power.unwrap_or(0)),
                Stat::Toughness | Stat::BaseToughness => i64::from(front.toughness.unwrap_or(0)),
                Stat::PowerPlusToughness => {
                    i64::from(front.power.unwrap_or(0)) + i64::from(front.toughness.unwrap_or(0))
                }
                Stat::PowerParity => i64::from(front.power.unwrap_or(0)).rem_euclid(2),
            };
            let power = || i64::from(front.power.unwrap_or(0));
            if value.is_parity() {
                return parity_holds(have, cmp, value);
            }
            cmp.holds_wide(have, stat_value(value, x, power))
        }
        // A split card's mana cost is its two halves' together (see CR 709.4b), which is never
        // one cost of a list such as {0} and {1}, so only a card of one face is compared.
        Filter::ManaCostIs(costs) => {
            back.is_none() && front.has_mana_cost && costs.contains(&front.cost)
        }
        // A split card has the {X} of either half (see CR 709.4b).
        Filter::ManaCostHasX => {
            front.has_mana_cost && front.cost.x > 0
                || back.is_some_and(|f| f.has_mana_cost && f.cost.x > 0)
        }
        Filter::ManaCostHasColor(set) => either_cost_has_color(front, back, set.read(words)),
        Filter::HasPhyrexianMana => on_either(front, back, |face| {
            face.has_mana_cost && face.cost.phyrexian() > 0
        }),
        // A conditional flashback is had only in a graveyard, which a printed card is not in.
        Filter::HasFlashback => {
            !front.cast_condition_of_flashback && combined::prints_flashback(front)
        }
        // A split card has the abilities of both halves (see CR 709.4c).
        Filter::HasFreerunning => on_either(front, back, |face| {
            face.prints_keyword(CostKeyword::Freerunning)
        }),
        Filter::HasDisguise => combined::prints_disguise(front),
        Filter::HasMorph => combined::prints_morph(front),
        Filter::HasDisturb => front.has_disturb(),
        Filter::HasEmbalm => front.has_embalm(),
        Filter::HasEternalize => front.has_eternalize(),
        Filter::HasKicker => on_either(front, back, prints_kicker),
        Filter::HasUnearth => own_abilities::prints_unearth(front),
        Filter::HasLevelUp => prints_level_up(front),
        Filter::HasModular => prints_modular(front),
        Filter::HasFading => prints_counter_keyword(front, vellum_card::CounterKeyword::Fading),
        Filter::HasCumulativeUpkeep => prints_cumulative_upkeep(front),
        Filter::HasSuspend => front.abilities.iter().any(vellum_card::Ability::is_suspend_trigger),
        Filter::CommanderKeyword(keyword) => prints_commander_keyword(front, *keyword),
        Filter::HasPartner => own_abilities::prints_partner(front),
        Filter::HasProtection => front.abilities.iter().any(|ability| {
            (ability.layer()).is_some_and(|spec| {
                is_on_the_face(spec)
                    && (spec.modifications.iter())
                        .any(|m| matches!(m, Modification::AddProtection(_)))
            })
        }),
        Filter::HasCycling => on_either(front, back, prints_cycling),
        Filter::HasMutate => front.has_mutate(),
        Filter::HasCascade => front.has_cascade(),
        Filter::HasMadness => front.has_madness(),
        Filter::HasAwaken => front.has_awaken(),
        Filter::HasForetell => on_either(front, back, prints_foretell),
        Filter::HasAdventure => front.has_adventure,
        Filter::EnchantsCreature => front.enchants_creature(),
        Filter::DoubleFaced => double_faced,
        Filter::Modal => combined::is_modal(front) || back.is_some_and(combined::is_modal),
        Filter::WithToxic => prints_toxic(front) || back.is_some_and(prints_toxic),
        Filter::NoAbilities => no_abilities::prints_none(front) && back.is_none_or(no_abilities::prints_none),
        Filter::HasActivatedAbility => on_either(front, back, activated::prints_one),
        Filter::HasNonManaActivatedAbility => {
            on_either(front, back, activated::prints_one_beyond_mana)
        }
        Filter::HasTapAbility => on_either(front, back, activated::prints_one_with_tap),
        Filter::HasRampage => on_either(front, back, activated::prints_rampage),
        Filter::HasManaAbility => on_either(front, back, activated::prints_mana),
        Filter::Historic => on_either(front, back, combined::prints_historic),
        Filter::Named(name) => front.name == name || back.is_some_and(|f| f.name == name),
        Filter::NameFirstPrintedIn(set) => {
            set.names.contains(&front.name) || back.is_some_and(|f| set.names.contains(&f.name))
        }
        Filter::Not(f) => !passes(f),
        Filter::All(fs) => fs.iter().all(passes),
        Filter::AnyOf(fs) => fs.iter().any(passes),
        Filter::Attacking
        | Filter::CouldProduceColorless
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
        | Filter::Commander
        | Filter::SameNameAs(_)
        | Filter::SameNameAsSplicedOnto(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::AttackingSameAs(_)
        | Filter::OneOf(_) | Filter::CreatedWithThis
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        | Filter::HasWarp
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
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::Saddled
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
        // The setup notes these colors for a game's players, and this reads a card on its own.
        | Filter::ColorNotedInDraft(_)
        | Filter::CreatureTypeNotedInDraft(_)
        // A card that is no spell on the stack was not cast.
        | Filter::CastFrom(_)
        // A card that is no spell on the stack targets nothing.
        | Filter::Targets { .. }
        | Filter::InZone(_)
        // A card read on its own has no game to say what was noted.
        | Filter::NameNotedInDraft(_) => false,
    }
}
