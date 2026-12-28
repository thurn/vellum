//! The creatures that station permanents using their toughness, as "Each creature you control
//! with toughness greater than its power stations permanents using its toughness rather than its
//! power." says.
//!
//! Implements: CR 702.184c

use vellum_card::{Governed, Objects, Players, Stat, StatValue};
use vellum_kernel::Number as _;
use vellum_kernel::state::LastKnown;

use super::{maker_of, object_rules, own_condition_holds};
use crate::filter::{Evaluate, Filter};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{ObjectRef, RuleKind, Rules, State};
use crate::table::GameTable;

/// Whether `creature`, which a station cost tapped, stations with its toughness rather than its
/// power ([CR 702.184c]): "Static abilities may modify the result of a station ability by causing it
/// to use a characteristic other than the tapped creature's power to determine the number of
/// counters placed on the permanent with the station ability."
///
/// Read as the ability resolves, so a permanent that said it when the ability was activated and
/// has since left says nothing, while a creature that has left is read as it last existed (see CR
/// 608.2h). One test while no card of the game says it.
///
/// [CR 702.184c]: https://yawgatog.com/resources/magic-rules/#R702184c
#[inline]
pub fn stations_with_toughness<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    creature: ObjectRef<L>,
) -> bool {
    let of_kind = t.rules_of(RuleKind::StationsWith);
    !of_kind.is_empty() && says_toughness(s, t, creature, of_kind)
}

#[cold]
#[inline(never)]
fn says_toughness<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    creature: ObjectRef<L>,
    of_kind: Rules,
) -> bool {
    let lost = s.any_abilities_lost();
    s.permanents_with_derived().any(|(maker, d)| {
        object_rules(s, t, maker).common(of_kind).iter().any(|id| {
            let Governed::StationsWith {
                creatures: Objects::All { filter, .. },
                ..
            } = t.rule(id).what
            else {
                unreachable!("a rule change of the kind that says how creatures station");
            };
            (!lost || maker_of(s, t, maker, id).is_some())
                && own_condition_holds(s, t, maker, id)
                && if s.is_current(creature) {
                    filter.matches(s, t, creature.slot, d.controller, &s.words_of(maker))
                } else {
                    s.last_known(creature)
                        .is_some_and(|row| accepts_row(filter, row, d.controller))
                }
        })
    })
}

/// Whether `filter`, read for `you`, accepts a permanent as `row` says it last was. The card
/// table admits only the filters a row answers ([`Filter::reads_last_known_row`]).
#[allow(clippy::too_many_lines, reason = "one arm per filter")]
fn accepts_row<L: Layout>(filter: Filter, row: &LastKnown<L>, you: Seat) -> bool {
    let known = &row.derived;
    match filter {
        Filter::Any | Filter::Whose(Players::EachPlayer) => true,
        Filter::Types(types) => known.types.intersects(types),
        Filter::Token => row.is_token(),
        Filter::Whose(Players::You) => known.controller == you,
        Filter::Whose(Players::EachOpponent) => known.controller != you,
        Filter::Stat { stat, cmp, value } => {
            let power = known.power.to_i64();
            let have = match stat {
                Stat::Toughness => known.toughness.to_i64(),
                Stat::PowerPlusToughness => power.saturating_add(known.toughness.to_i64()),
                Stat::Power | Stat::ManaValue => power,
            };
            let limit = if let StatValue::Number(n) = value {
                n.into()
            } else {
                power
            };
            cmp.holds_wide(have, limit)
        }
        Filter::Not(filter) => !accepts_row(*filter, row, you),
        Filter::All(filters) => filters.iter().all(|&f| accepts_row(f, row, you)),
        Filter::AnyOf(filters) => filters.iter().any(|&f| accepts_row(f, row, you)),
        Filter::Supertypes(_)
        | Filter::Historic
        | Filter::Keywords(_)
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::Colored
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Tapped
        | Filter::AttackedThisCombat
        | Filter::ActivatedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::RepresentedByCard
        | Filter::SpellCastOrdinalThisTurn(_)
        | Filter::HasDealtDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredSinceYourLastTurnEnded
        | Filter::EnteredUnderYouThisTurn
        | Filter::PutCounterOnThisTurn
        | Filter::WithCounter(_)
        | Filter::CountersAtLeast(..)
        | Filter::Commander
        | Filter::Named(_)
        | Filter::SameNameAs(_)
        | Filter::SameNameAsSplicedOnto(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesColorWithObjects(_)
        | Filter::SharesOneOf(..)
        | Filter::CouldBeTargetedBy(_)
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        | Filter::OneOf(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::Greatest(..)
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::GreatestOfController(..)
        | Filter::LeastOfController(..)
        | Filter::Least(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::SharesColorWith(_)
        | Filter::SharesColorWithLibraryTop
        | Filter::SharesLandTypeWith(_)
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::HasPhyrexianMana
        | Filter::InZone(_)
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayer(_)
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::EnteredThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::Goaded
        | Filter::Renowned
        | Filter::Suspected
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::Saddled
        | Filter::CrewedByThisThisTurn
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Blocking
        | Filter::Blocked
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        | Filter::Targets { .. }
        | Filter::HasFlashback
        | Filter::HasFreerunning
        | Filter::HasDisguise
        | Filter::HasMorph
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::HasCycling
        | Filter::HasUnearth
        | Filter::HasLevelUp
        | Filter::HasModular
        | Filter::HasAdventure
        | Filter::EnchantsCreature
        | Filter::DoubleFaced
        | Filter::Modal
        | Filter::CastFromOwnersHand
        | Filter::Modified
        | Filter::Equipped
        | Filter::EquippedWith(_)
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::SharesColorWithThis
        | Filter::EnchantedByAnother
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasTapAbility
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities => {
            unreachable!("a filter the card table admits for a rule about stationing")
        }
    }
}
