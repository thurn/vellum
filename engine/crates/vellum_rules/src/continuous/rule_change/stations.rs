//! What creatures station permanents with, where it is not their power: "Each creature you control
//! with toughness greater than its power stations permanents using its toughness rather than its
//! power." and "Sulu stations Spacecraft ... as though his power were tripled."
//!
//! Implements: CR 702.184c

use vellum_card::{Governed, Objects, Players, Stat, StatValue, Subtype};
use vellum_kernel::Number as _;
use vellum_kernel::state::LastKnown;

use super::{maker_of, object_rules, own_condition_holds};
use crate::filter::{Evaluate, Filter};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{ObjectRef, RuleKind, Rules, State};
use crate::table::GameTable;

/// What a creature stations with: the number of counters a station ability puts for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StationsBy {
    Power,
    /// As though its power were this many times as great.
    PowerTimes(i64),
    Toughness,
}

impl StationsBy {
    /// The number, for a creature with this power and toughness.
    pub const fn number(self, power: i64, toughness: i64) -> i64 {
        match self {
            StationsBy::Power => power,
            StationsBy::PowerTimes(factor) => power.saturating_mul(factor),
            StationsBy::Toughness => toughness,
        }
    }
}

/// What the creature in `slot`, which could be tapped for the station ability being activated,
/// stations with ([`stations_by`]): that ability is the last on the stack while its cost is paid.
pub fn stations_by_now<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> StationsBy {
    let onto = || {
        let source = s.stack().last()?.source()?;
        s.is_current(source).then_some(source.slot)
    };
    stations_by(s, t, s.object_ref(slot), &onto)
}

/// What `creature`, which a cost tapped to station the permanent `onto` finds, stations with
/// ([CR 702.184c]): "Static abilities may modify the result of a station ability by causing it to use a characteristic other than the
/// tapped creature's power to determine the number of counters placed on the permanent with the
/// station ability."
///
/// Read as the ability resolves, so another permanent that said it when the ability was activated
/// and has since left says nothing, while a creature that has left is read as it last existed, what
/// it says of itself included (see CR 608.2h). One test while no card of the game says it.
///
/// [CR 702.184c]: https://yawgatog.com/resources/magic-rules/#R702184c
#[inline]
pub fn stations_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    creature: ObjectRef<L>,
    onto: &dyn Fn() -> Option<L::Slot>,
) -> StationsBy {
    let of_kind = t.rules_of(RuleKind::StationsWith);
    if of_kind.is_empty() {
        StationsBy::Power
    } else {
        said_of(s, t, creature, onto(), of_kind)
    }
}

/// [`stations_by`] in a game with a card that changes it. A power that is tripled counts for nothing
/// where the creature uses its toughness instead, and is tripled for a Spacecraft alone (see
/// [CR 609.4]): "This applies only to the stated effect."
///
/// [CR 609.4]: https://yawgatog.com/resources/magic-rules/#R6094
#[cold]
#[inline(never)]
fn said_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    creature: ObjectRef<L>,
    onto: Option<L::Slot>,
    of_kind: Rules,
) -> StationsBy {
    if says_toughness(s, t, creature, of_kind) {
        return StationsBy::Toughness;
    }
    // "Stations Spacecraft as though ...": a Planet is stationed with its power (see CR 609.4).
    let spacecraft = onto
        .is_some_and(|onto| (s.derived(onto).subtypes).contains(t.subtypes(), Subtype::Spacecraft));
    if !spacecraft {
        return StationsBy::Power;
    }
    let mut factor = 1_i64;
    let mut times = |what: Governed| {
        if let Governed::StationsWithPowerTimes { factor: n, .. } = what {
            factor = factor.saturating_mul(n.into());
        }
    };
    if s.is_current(creature) {
        let slot = creature.slot;
        for id in object_rules(s, t, slot).common(of_kind).iter() {
            if (!s.abilities_may_be_lost() || maker_of(s, t, slot, id).is_some())
                && own_condition_holds(s, t, slot, id)
            {
                times(t.rule(id).what);
            }
        }
    } else if let Some(row) = s.last_known(creature) {
        row.each_own_ability(t, &mut |ability| {
            if let Some(rule) = ability.rule() {
                times(rule.what);
            }
        });
    }
    if factor == 1 {
        StationsBy::Power
    } else {
        StationsBy::PowerTimes(factor)
    }
}

/// Whether a permanent on the battlefield says that `creature` stations with its toughness.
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
                return false;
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
                Stat::Toughness | Stat::BaseToughness => known.toughness.to_i64(),
                Stat::PowerPlusToughness => power.saturating_add(known.toughness.to_i64()),
                Stat::Power | Stat::ManaValue | Stat::BasePower => power,
                Stat::PowerParity => power.rem_euclid(2),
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
        | Filter::ColorNotedInDraft(_)
        | Filter::CreatureTypeNotedInDraft(_)
        | Filter::CreatureTypeCountAtLeast(_)
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Tapped
        | Filter::AttackedThisCombat
        | Filter::EnlistedThisCombat
        | Filter::TurnedUpThisTurn
        | Filter::Past(_)
        | Filter::ActivatedThisTurn
        | Filter::CouldHaveAttackedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep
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
        | Filter::WithCounter(_)
        | Filter::CountersAtLeast(..)
        | Filter::Commander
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
        | Filter::OneOf(_)
        | Filter::CreatedWithThis
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::AttackingSameAs(_)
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
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::ManaCostHasColor(_)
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
        | Filter::AttackingPlayerOrPlaneswalkers(_)
        | Filter::AttackingAlone
        | Filter::AttackingAnotherPlayerThan(_)
        | Filter::AttackingPlayer(_)
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::EnteredThisTurn
        | Filter::CameUnderControlThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::ExiledWithCardsNamed(_)
        | Filter::GraveArrival(_)
        | Filter::Goaded
        | Filter::Renowned
        | Filter::Stickered(_)
        | Filter::Suspected
        | Filter::Prepared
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
        | Filter::Blocking
        | Filter::Blocked
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        | Filter::Targets { .. }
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
        | Filter::HasRampage
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities => {
            unreachable!("a filter the card table admits for a rule about stationing")
        }
    }
}
