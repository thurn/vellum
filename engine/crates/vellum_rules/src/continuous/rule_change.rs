//! Rule changes: what the rules ask of the rule changes in force, whether a static ability
//! or a resolved effect makes them
//! (see [CR 613.11](https://yawgatog.com/resources/magic-rules/#R61311)): "Some continuous
//! effects affect game rules rather than objects."
//!
//! A rule change is data (`vellum_card`'s `RuleChange`), which a game numbers
//! (`vellum_kernel`'s `rule_changes`). The set in force for a player is kept current with
//! the layers ([`crate::continuous::layers`]) and by the Effects store, and the card table has the set
//! of each kind a check here asks about, so asking while none of that kind is in force is
//! one AND and walks nothing. Only when one is does a check read what it says: the spells
//! its filter accepts, or its condition. Which permanent makes a change is found only to
//! tell a player why.
//!
//! Implements: CR 702.11c

use vellum_card::{Amount, Comparison, Condition, Governed, Objects, Players, RuleChange};
use vellum_kernel::query::Copiable;
use vellum_kernel::reference::Spell;

use crate::card::Face;
use crate::combat::attackable;
use crate::continuous::layers;
use crate::filter::{self, Evaluate, Filter};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{RuleId, RuleKind, Rules, State};
use crate::table::{Capability, GameTable};

mod cast_limit;
mod composed;
mod conditions;
mod counter;
mod crews;
mod equip;
mod graveyard_targets;
pub(crate) mod groups;
mod hexproof;
mod legends;
mod lethal;
mod locks;
mod makers;
mod more_blocks;
mod named;
mod permanent_rules;
mod player;
mod player_targets;
mod sacrifice;
mod spelled;
mod spend;
mod stations;
mod suspicion;
mod umbra;
mod zone;

use composed::accepts_composed;
use conditions::own_condition_holds_against;
pub(super) use conditions::{any_maker_holds, in_a_scene, maker_of, own_condition_holds};

pub(crate) use cast_limit::{
    CastProbe, least_allowed_x, prohibited_x_values, prohibits_cast_at_x, raised_least_x,
};
pub(crate) use counter::protects_abilities;
pub(crate) use crews::cant_crew;
pub use crews::crew_power;
pub(crate) use equip::{equip_begun, equips_as_instant, first_equip_is_free};
pub(crate) use graveyard_targets::targetable_in_graveyards;
pub(crate) use hexproof::ignores_hexproof;
pub use hexproof::ward_never_triggers;
pub(crate) use legends::exempt_legends;
pub(crate) use lethal::judged_by_power;
pub use lethal::lethal_total;
pub(crate) use locks::{Lock, mana_locked, prohibitions, simple_lock_types, unprohibited};
pub(crate) use makers::{
    each_maker, library_makers, makers, permissions, unused_ability, unused_library_maker,
    unused_library_makers, unused_this_turn,
};
pub(crate) use more_blocks::{more_blocks, multiple_blocks_possible};
pub(crate) use permanent_rules::{
    attackers_allowed, boasts_again, cant_get_counters, entering_cant_get_counters, loyalty_again,
    permanent_cant_get_counters, too_new_to_tap,
};
use player::player_rules_of;
pub use player::{
    cant_gain_life, keeps_unspent_mana, maximum_hand, protected_from_everything,
    protected_from_opponents,
};
pub(crate) use player::{
    draws_allowed, exhaust_begun, exhausts_again, life_can_change, life_can_rise, limits_draws,
    on_any_turn, player_rule_any, settle_for_draws, unspent_mana,
};
pub(crate) use player::{player_protection_maker, protected_from, protection_giver};
pub(crate) use player_targets::{filter_player_targets, player_targeting_blocked};
pub(crate) use sacrifice::{cant_be_sacrificed, cant_turn_face_up, sacrificable, says_of_itself};
pub(crate) use spelled::Spelled;
pub use spend::{SpendsToActivate, spends_to_activate};
pub use stations::stations_with_toughness;
pub(crate) use suspicion::cant_become_suspected;
pub(crate) use umbra::umbra_armors;
pub(crate) use zone::{
    prohibits_cast_from_zone, prohibits_entry_move, prohibits_land_from_zone,
    prohibits_play_from_zone,
};

/// Whether a rule change in force has `player` cast the spell `face` would be only when
/// they could cast a sorcery, as a static ability "Each opponent can cast spells only any
/// time they could cast a sorcery." does each opponent. A prohibition beats a permission
/// (see [CR 101.2](https://yawgatog.com/resources/magic-rules/#R1012)): "When a rule or effect
/// allows or directs something to happen, and another effect states that it can't happen,
/// the "can't" effect takes precedence."
#[inline]
pub fn cast_only_as_sorcery<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: &Face,
) -> bool {
    governs_cast(s, t, RuleKind::CastOnlyAsSorcery, player, face)
}

/// Whether a rule change in force lets `player` cast the spell `face` would be any time
/// they could cast an instant, as "You may cast sorcery spells as though they had flash."
/// does (see [CR 702.8a](https://yawgatog.com/resources/magic-rules/#R7028a)).
#[inline]
pub fn cast_as_instant<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, face: &Face) -> bool {
    governs_cast(s, t, RuleKind::CastAsInstant, player, face)
}

/// Whether any rule change in force prohibits `player` from casting `spell` from `slot`.
/// A rule can check the spell's characteristics, its name, or the zone it comes from (see
/// [CR 601.3](https://yawgatog.com/resources/magic-rules/#R6013)): "A player can begin to cast
/// a spell only if a rule or effect allows that player to cast it and no rule or effect
/// prohibits that player from casting it." Only the half of a split card being cast is
/// evaluated (see [CR 709.3a](https://yawgatog.com/resources/magic-rules/#R7093a)).
#[inline]
#[allow(clippy::too_many_arguments)]
pub(crate) fn prohibits_cast<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    spell: impl Fn() -> Copiable<L>,
    face: &Face,
    min_x: impl FnOnce() -> u64,
    probe: &CastProbe,
) -> bool {
    let cant = t.rules_of(RuleKind::CantCast);
    let named = t.rules_of(RuleKind::CantCastNamed);
    let zones = t.rules_of(RuleKind::CantCastFromZone);
    if cant.union(named).union(zones).is_empty() {
        return false;
    }
    (!cant.is_empty() && {
        // A spell cast transformed has the mana value of its front face (see CR 712.6b).
        let valued = if face.uses_front_mana_value() {
            spell().front_face(t)
        } else {
            face
        };
        cast_limit::prohibits_cast_valued(s, t, player, face, valued, min_x(), probe)
    }) || (!named.is_empty() && named::casts_a_prohibited_name(s, t, named, player, spell()))
        || prohibits_cast_from_zone(s, t, player, slot, face)
}

/// Whether a rule change of `kind` in force for `player` governs their casting the spell
/// `face` would be: one AND while none of that kind is in force for them.
#[inline]
fn governs_cast<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    kind: RuleKind,
    player: Seat,
    face: &Face,
) -> bool {
    let in_force = s.rules_for(player).common(t.rules_of(kind));
    !in_force.is_empty()
        && (!in_force.common(t.rules_of_every_spell()).is_empty()
            || governs_a_cast_of(t, in_force, face))
}

/// Whether one of `rules`, which govern casting, governs casting the spell `face` would be.
/// Out of line: a check comes here only while a rule change of its kind that reads a filter
/// is in force, and inlined it keeps the timing of every spell from being inlined into the
/// casting options (the rollout benchmark counts 0.75% more instructions with it inline).
#[inline(never)]
fn governs_a_cast_of(t: &GameTable, rules: Rules, face: &Face) -> bool {
    rules
        .iter()
        .any(|id| accepts(spells_of(t.rule(id)), face, 0))
}

/// Whether the active player skips the given step under a rule in force
/// (see [CR 500.11]): "To skip a step, phase, or turn is to proceed past it as though
/// it didn’t exist."
///
/// The end of the step before can change what the layers read, as attacking creatures leave
/// combat (see [CR 511.3]: "all creatures, battles, and planeswalkers are removed from
/// combat"), so this refreshes them first. Without a card that skips a step, it reads nothing.
///
/// [`Full`] as [`layers::refresh`] gives it.
///
/// [CR 500.11]: https://yawgatog.com/resources/magic-rules/#R50011
/// [CR 511.3]: https://yawgatog.com/resources/magic-rules/#R5113
pub(crate) fn skips_step<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    step: crate::state::TurnStep,
) -> Result<bool, Full> {
    let of_kind = t.rules_of(RuleKind::SkipStep);
    if of_kind.is_empty() {
        return Ok(false);
    }
    layers::refresh(s, t, sink)?;
    Ok(s.rules_for(s.turn().active())
        .common(of_kind)
        .iter()
        .any(|id| matches!(t.rule(id).what, Governed::TakeStep(at) if at == step)))
}

/// The spells a rule change that governs casting is about.
///
/// # Panics
///
/// For one that governs something else, which no caller gives.
#[inline]
#[allow(
    clippy::too_many_lines,
    reason = "every governed action is matched explicitly"
)]
fn spells_of(rule: &RuleChange) -> Filter {
    match rule.what {
        Governed::CastSpells(filter) => filter,
        Governed::CastNamed(_)
        | Governed::CastFromZone { .. }
        | Governed::PlayFromZone { .. }
        | Governed::EnterFromZone { .. }
        | Governed::ActivateLoyaltyAbilities(_)
        | Governed::Block(_)
        | Governed::UntapInUntapStep(_)
        | Governed::LegendRule(_)
        | Governed::RemoveDamageInCleanup(_)
        | Governed::BeSacrificed(_)
        | Governed::CantPhaseIn(_)
        | Governed::BecomeSuspected(_)
        | Governed::Crew(_)
        | Governed::SpellXAtMost(_)
        | Governed::CantTargetWhenCasting(_)
        | Governed::UmbraArmor(_)
        | Governed::UntapAtMost { .. }
        | Governed::TurnFaceUp(_)
        | Governed::IgnoreHexproof(_)
        | Governed::TriggerWard(_)
        | Governed::BeAttackedWithPlaneswalkers
        | Governed::BeAttacked(_)
        | Governed::StationsWith { .. }
        | Governed::CrewsWith { .. }
        | Governed::BlockAnyNumber(_)
        | Governed::BlockAdditional(..)
        | Governed::Attack(_)
        | Governed::AttackOrBlock(_)
        | Governed::AttackYouOrYourPlaneswalkers(_)
        | Governed::AttackItsOwner(_)
        | Governed::ActivateAbilities { .. }
        | Governed::ActivateAbilitiesOf(_)
        | Governed::Counter(_)
        | Governed::SpellCap { .. }
        | Governed::SpellCosts { .. }
        | Governed::AbilityCosts(_)
        | Governed::AbilityCostsBy { .. }
        | Governed::UnlockCosts(_)
        | Governed::AlternativeCost { .. }
        | Governed::GrantWarp { .. }
        | Governed::CastFreeOnceEachTurn { .. }
        | Governed::CollectEvidenceInstead { .. }
        | Governed::KeyedCost { .. }
        | Governed::GrantPayment { .. }
        | Governed::LifeForMana(_)
        | Governed::LifeForLess { .. }
        | Governed::PayLifeToCastOrActivate
        | Governed::ManaAbilitiesCostLife { .. }
        | Governed::GrantEmerge { .. }
        | Governed::CounterAny
        | Governed::DrawDuringDrawStepOf(_)
        | Governed::TargetGraveyardCards
        | Governed::PreventDamage { .. }
        | Governed::PreventDamageBy { .. }
        | Governed::TakeStep(_)
        | Governed::Player(_)
        | Governed::PlayerProtection(_)
        | Governed::LoyaltyCosts(_)
        | Governed::ExtraDevotion(_)
        | Governed::SpendAsAnyColor(_)
        | Governed::SpendAnyTypeToCast(_)
        | Governed::SpendAnyTypeToActivate(_)
        | Governed::Equip(_)
        | Governed::SpendAsAnyColorToCast(_)
        | Governed::PlayFromExile { .. }
        | Governed::CastFromExile { .. }
        | Governed::PlayFromExileOnceEachTurn { .. }
        | Governed::MustBlock(_)
        | Governed::MustBeBlocked(_)
        | Governed::BeBlocked(_)
        | Governed::AttackDespiteDefender(_)
        | Governed::MustAttack(_)
        | Governed::BlocksAnyIfAble(_)
        | Governed::AttacksPlayerIfAble(_)
        | Governed::AttacksOthersIfAble(_)
        | Governed::Goaded
        | Governed::Alone { .. }
        | Governed::CombatLimit { .. }
        | Governed::BlockedBy { .. }
        | Governed::BlocksOnly { .. }
        | Governed::BlocksIfAble { .. }
        | Governed::AssignsCombatDamage { .. }
        | Governed::AttackCost(_)
        | Governed::AttackCostWithPlaneswalkers(_)
        | Governed::BlockCost(_)
        | Governed::MaximumHandSize(_)
        | Governed::ExtraLandPlays(_)
        | Governed::PayLifeFromLibrary
        | Governed::PlayLandsFrom(_)
        | Governed::PlayMatchingLandsFrom { .. }
        | Governed::UntapDuringUntapStepOf { .. }
        | Governed::TriggersAgain { .. }
        | Governed::EnteringCausesNoTriggers(_)
        | Governed::EnteringCausesNoTriggersOf { .. }
        | Governed::OfPermanents { .. }
        | Governed::GetCounters(_)
        | Governed::VentureCap(_)
        | Governed::CastExiledWithThis { .. }
        | Governed::CastOwnedExiledWithThis { .. }
        | Governed::PlayExiledFreeOnceOnYourTurn
        | Governed::PlayExiledWithThis
        | Governed::CastFromLibraryTop { .. }
        | Governed::CastFromLibraryTopOnceEachTurn { .. }
        | Governed::CastFromLibraryTopWithParts { .. }
        | Governed::PlotFromLibraryTop
        | Governed::PlayOpponentLibraryTop { .. }
        | Governed::CastFromGraveyard { .. }
        | Governed::CastOnceFromGraveyard { .. }
        | Governed::CastFromAnyGraveyard { .. } => unreachable!("a rule change about casting"),
    }
}

/// Whether a spell with `face` passes a filter of its own characteristics. `x` is the
/// announced X for a spell on the stack, including while probing the cost of a cast. The
/// card table admits only these filters (`vellum_kernel`'s `rule_changes::RuleKind::of`).
#[inline]
#[allow(clippy::too_many_lines, reason = "one arm per filter")]
pub(crate) fn accepts(filter: Filter, face: &Face, x: u64) -> bool {
    match filter {
        Filter::Any => true,
        Filter::Types(types) => face.types.intersects(types),
        Filter::Not(&Filter::Types(types)) => !face.types.intersects(types),
        filter @ (Filter::Supertypes(_)
        | Filter::Historic
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::Colored
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayer(_)
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::HasDealtDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::AttackedThisCombat
        | Filter::ActivatedThisTurn
        | Filter::AttackedThisTurn
        | Filter::WithCounter(_)
        | Filter::Tapped
        | Filter::Token
        | Filter::Commander
        | Filter::Named(_)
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
        | Filter::HasDisturb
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
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::Targets { .. }
        | Filter::SameNameAs(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::OneOf(_)
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        | Filter::Not(_)
        | Filter::All(_)
        | Filter::AnyOf(_)
        | Filter::InZone(_)) => accepts_composed(filter, face, None, x),
    }
}

/// [`accepts`], for a spell whose types may differ from those of its face ([`Spelled`]).
#[inline]
pub(crate) fn accepts_spelled(
    filter: Filter,
    face: &Face,
    spelled: Option<&Spelled>,
    x: u64,
) -> bool {
    match spelled {
        None => accepts(filter, face, x),
        Some(_) => accepts_composed(filter, face, spelled, x),
    }
}

/// Whether the loyalty abilities of the permanent in `slot` may be activated any time its
/// controller could cast an instant, through a static ability of its own whose condition
/// holds ([`own_rule_holds`]). The usual timing is "during a main phase of their turn"
/// (see [CR 606.3]).
///
/// [CR 606.3]: https://yawgatog.com/resources/magic-rules/#R6063
#[inline]
pub fn loyalty_as_instant<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    own_rule_holds(s, t, slot, RuleKind::LoyaltyAsInstant)
}

/// Whether the creature in `slot` can't block, as "This creature can't block." and
/// "Enchanted creature can't attack or block." say (see [CR 509.1a]): "The defending player
/// chooses which creatures they control, if any, will block." A prohibition beats a
/// permission (see [CR 101.2]): "When a rule or effect allows or directs something to happen,
/// and another effect states that it can't happen, the "can't" effect takes precedence."
/// Made by a static ability of its own about itself, or of an Aura or Equipment attached to
/// it about the creature it is attached to ([`super::combat_rules::attached_ban`]), whose
/// condition holds; or started on the creature by a resolved effect, "Target creature can't
/// block this turn." ([`restricted_by_an_effect`]); or of a set it is in, "Creatures without
/// flying can't block this turn." ([`groups`]).
///
/// [CR 509.1a]: https://yawgatog.com/resources/magic-rules/#R5091a
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
#[inline]
pub(crate) fn cant_block<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let of_kind = t.rules_of(RuleKind::CantBlock);
    if of_kind.is_empty() {
        return false;
    }
    let own = object_rules(s, t, slot).common(of_kind);
    own.iter().any(|id| {
        t.rule(id).what.about() == Some(vellum_card::Objects::This)
            && own_condition_holds(s, t, slot, id)
    }) || super::combat_rules::attached_ban(s, t, slot, of_kind)
        || restricted_by_an_effect(s, slot, of_kind)
        || groups::includes(s, t, slot, RuleKind::CantBlock)
}

/// Whether the creature's static ability lets it block more than one attacker (see CR 509.1a).
#[cold]
pub(crate) fn can_block_any_number<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let of_kind = t.rules_of(RuleKind::BlockAnyNumber);
    if of_kind.is_empty() {
        return false;
    }
    object_rules(s, t, slot).common(of_kind).iter().any(|id| {
        (!s.abilities_may_be_lost() || maker_of(s, t, slot, id).is_some())
            && own_condition_holds(s, t, slot, id)
    })
}

/// Whether the creature in `slot` can't attack, because it can attack no defending player and
/// no planeswalker one controls, as "This creature can't attack unless defending player
/// controls an Island." says of a defending player with no Island (see [CR 508.1c]): "The
/// active player checks each creature they control to see whether it's affected by any
/// restrictions (effects that say a creature can't attack, or that it can't attack unless
/// some condition is met)." Made by a static ability of its own whose condition holds. A
/// creature that some players' permanents keep from attacking them
/// ([`attackable::barred_by_permanents`]) may still attack another player or a battle. Asked
/// only in a game whose cards can say it ([`attacks_restricted`]).
///
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
#[cold]
#[inline(never)]
pub(crate) fn cant_attack<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let of_kind = t.rules_of(RuleKind::CantAttack);
    let barred = attackable::barred_by_permanents(s, t, slot);
    let may_face = |player| !attack_forbidden(s, t, slot, player, of_kind);
    restricted_by_an_effect(s, slot, of_kind)
        || !((s.defending_players()).any(|player| {
            may_face(player) && attackable::may_attack_player_or_walker(s, t, barred, player)
        }) || (!barred.unattackable().is_empty() && attackable::battle_left(s, may_face)))
        || super::combat_rules::forbidden_by_a_permanent(s, t, slot)
        || super::combat_rules::attached_ban(s, t, slot, of_kind)
}

/// Whether some card of the game restricts attacking ([`cant_attack`]): one test, so that a
/// declaration of attackers in a game with none asks nothing of each creature.
#[inline]
pub(crate) fn attacks_restricted(t: &GameTable) -> bool {
    !t.rules_restricting_attacks().is_empty()
}

/// Whether the creature in `slot` can't attack `defending` ([`cant_attack`]): a condition that
/// names the defending player is asked of them. It is read for the creature's controller,
/// through the words of the creature's text (see [CR 612.1]): "This can apply to any words or symbols printed
/// on that object, but generally affects only that object’s rules text". So a creature whose
/// "Island" reads as "Swamp" can attack only a player who controls a Swamp.
///
/// [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121
pub(crate) fn attack_forbidden<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    defending: Seat,
    of_kind: Rules,
) -> bool {
    let own = object_rules(s, t, slot).common(of_kind);
    own.iter().any(|id| {
        bans_itself(t.rule(id).what) && own_condition_holds_against(s, t, slot, id, Some(defending))
    })
}

/// Why the creature in `slot` can't attack any defending player, if a rule change forbids it
/// (see [CR 508.1c]): "The active player checks each creature they control to see whether it's
/// affected by any restrictions (effects that say a creature can't attack, or that it can't
/// attack unless some condition is met)." When the restriction requires the defending player
/// to control a permanent of one subtype, the refusal names that subtype after text-changing
/// effects (see [CR 612.1]).
///
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
/// [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121
#[cold]
#[inline(never)]
pub(crate) fn attack_refusal<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<crate::decision::Refusal<L>> {
    if super::combat_rules::forbidden_by_a_permanent(s, t, slot) {
        return Some(crate::decision::Refusal::CantAttack);
    }
    let barred = attackable::barred_by_permanents(s, t, slot).unattackable();
    if !barred.is_empty() && cant_attack(s, t, slot) {
        return Some(crate::decision::Refusal::CantAttack);
    }
    let of_kind = t.rules_of(RuleKind::CantAttack);
    if of_kind.is_empty() {
        return None;
    }
    if restricted_by_an_effect(s, slot, of_kind)
        || super::combat_rules::attached_ban(s, t, slot, of_kind)
    {
        return Some(crate::decision::Refusal::CantAttack);
    }
    let own = object_rules(s, t, slot).common(of_kind);
    let mut reason = None;
    for defending in s.defending_players().in_seat_order() {
        let against = own.iter().find_map(|id| {
            (bans_itself(t.rule(id).what)
                && own_condition_holds_against(s, t, slot, id, Some(defending)))
            .then(|| match defender_needs(t, id) {
                Some(word) => crate::decision::Refusal::DefenderNeeds(word.read(&s.words_of(slot))),
                None => crate::decision::Refusal::CantAttack,
            })
        });
        reason.get_or_insert(against?);
    }
    reason
}

/// Whether a ban on attacking of [`RuleKind::CantAttack`] is about the creature whose static
/// ability makes it (see [CR 508.1c]): "effects that say a creature can't attack, or that it
/// can't attack unless some condition is met". A ban an Aura or Equipment makes of the creature
/// it is attached to is read of that creature ([`super::combat_rules::attached_ban`]).
///
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
fn bans_itself(what: Governed) -> bool {
    !matches!(
        what,
        Governed::Attack(vellum_card::Objects::AttachedTo)
            | Governed::AttackOrBlock(vellum_card::Objects::AttachedTo)
    )
}

/// The one subtype a permanent the defending player controls must have for the creature to attack
/// them, as "This creature can't attack unless defending player controls an Island." says, or
/// `None` for a ban with another condition or with none, or one that abilities with different
/// conditions make.
fn defender_needs(t: &GameTable, id: RuleId) -> Option<vellum_card::SubtypeWord> {
    if t.rule_conditions_differ(id) {
        return None;
    }
    let Some(Condition::Not(Condition::Compare(
        Amount::Count(Objects::InZoneOf {
            zone: vellum_card::Zone::Battlefield,
            players: Players::DefendingPlayer,
            filter: Filter::SubtypeWord(word),
        }),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))) = t.rule_condition(id)
    else {
        return None;
    };
    Some(*word)
}

/// Whether an effect of a resolved spell or ability in force on the creature in `slot` makes one
/// of `rules` of it: a restriction on attacking (see CR 508.1c) or on blocking (see CR 509.1b).
/// The effect names the creature it targeted, so it follows that creature to a new controller.
pub(super) fn restricted_by_an_effect<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    rules: Rules,
) -> bool {
    !rules.is_empty()
        && !s
            .effect_rules_on(s.object_ref(slot))
            .common(rules)
            .is_empty()
}

/// Whether the spell `spell` can't be countered (see [CR 701.6a]): "To counter a spell or ability
/// means to cancel it, removing it from the stack." A prohibition beats what would counter
/// it (see [CR 101.2]): "When a rule or effect allows or directs something to happen, and another
/// effect states that it can't happen, the "can't" effect takes precedence." Its own static
/// ability may say so, another rule may protect its controller's spells, or the mana spent
/// on it may protect it (see [CR 106.6]): "Some spells or abilities that
/// produce mana ... have an additional effect that affects the spell or ability that mana is
/// spent on".
///
/// [CR 701.6a]: https://yawgatog.com/resources/magic-rules/#R7016a
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
/// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
#[inline]
pub(crate) fn cant_be_countered<L: Layout>(s: &State<L>, t: &GameTable, spell: Spell<L>) -> bool {
    let of_kind = t.rules_of(RuleKind::CantBeCountered);
    if of_kind.is_empty() {
        return false;
    }
    countered_never(s, t, spell, of_kind)
}

/// [`cant_be_countered`] in a game whose cards can say it: whether the spell is on the stack
/// and a rule on the spell itself or one on its controller protects it.
#[cold]
#[inline(never)]
fn countered_never<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spell: Spell<L>,
    of_kind: Rules,
) -> bool {
    let Some(entry) = s.spell_entry(spell) else {
        return false;
    };
    let by_controller = t.rules_of(RuleKind::SpellsCantBeCountered);
    let of_spell = of_kind.without(by_controller);
    if !s.effect_rules_on(spell.into()).common(of_spell).is_empty() {
        return true;
    }
    let slot = spell.slot();
    let own = s.definition(slot).rules(t).common(of_spell);
    own.iter().any(|id| own_condition_holds(s, t, slot, id))
        || (!by_controller.is_empty()
            && counter::protects_spell(s, t, spell, entry.controller(), by_controller))
}

/// Whether a static ability of the permanent in `slot` whose condition holds makes a rule
/// change of `kind`, one asked of the permanent with the ability (see [CR 604.1]): "Static
/// abilities do something all the time rather than being activated or triggered." With no
/// such rule change among the game's cards one test, and with none on this permanent two.
///
/// No effect makes one: the card table refuses an ability whose effect would start a rule
/// change of these kinds about a permanent. The combat kinds, which an effect may start, are
/// read by `combat_rules::combat_rules_on` instead.
///
/// [CR 604.1]: https://yawgatog.com/resources/magic-rules/#R6041
// Out of line, as the compiler had it before a second rule kind was asked of an object: inlined
// into the decision builder and the blocker check it costs the rollout benchmark more.
#[inline(never)]
pub(crate) fn own_rule_holds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    kind: RuleKind,
) -> bool {
    let of_kind = t.rules_of(kind);
    if of_kind.is_empty() {
        return false;
    }
    // An effect may keep a permanent tapped, which the untap step reads apart (its
    // `untap_lock_apart`); no effect makes any other rule asked of a permanent.
    debug_assert!(
        kind == RuleKind::StaysTapped
            || (s.effect_rules_on(s.object_ref(slot)).common(of_kind)).is_empty(),
        "an effect that changes a rule asked of a permanent"
    );
    let own = object_rules(s, t, slot).common(of_kind);
    own.iter().any(|id| own_condition_holds(s, t, slot, id))
}

/// Whether a static ability keeps the permanent in `slot` tapped during its controller's untap
/// step (see CR 502.3): its own, or that of an Aura or Equipment attached to it, "Enchanted
/// creature doesn't untap during its controller's untap step."
pub(crate) fn static_untap_lock<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let of_kind = t.rules_of(RuleKind::StaysTapped);
    let own = object_rules(s, t, slot).common(of_kind);
    // An Aura's "Enchanted creature doesn't untap" is not of the Aura, and "Islands don't
    // untap" is of whatever its filter accepts ([`untap_lock_apart`]).
    own.iter().any(|id| {
        t.rule(id).what.about() == Some(vellum_card::Objects::This)
            && own_condition_holds(s, t, slot, id)
    }) || super::combat_rules::attached_ban(s, t, slot, of_kind)
}

/// Whether something other than [`static_untap_lock`] keeps the permanent in `slot` tapped during
/// its controller's untap step: an effect started on it, or a rule of a set it is in, "Islands
/// don't untap during their controllers' untap steps." ([`groups`]).
pub(crate) fn untap_lock_apart<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    restricted_by_an_effect(s, slot, t.rules_of(RuleKind::StaysTapped))
        || groups::includes(s, t, slot, RuleKind::StaysTapped)
}

/// Whether a static rule or an ongoing effect keeps a permanent tapped during its controller's
/// untap step. The client uses this to mark a tapped permanent
/// (see [CR 502.3](https://yawgatog.com/resources/magic-rules/#R5023)): "effects can keep one or
/// more of a player's permanents from untapping."
pub fn stays_tapped_in_untap<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let kind = t.rules_of(RuleKind::StaysTapped);
    crate::turn::lacks_counters_to_untap(s, t, slot)
        || !kind.is_empty() && (static_untap_lock(s, t, slot) || untap_lock_apart(s, t, slot))
}

/// The rule changes the static abilities of the permanent in `slot` make: those of the face
/// that is up and, of a merged permanent, those of the cards under it (see [CR 702.140e]): "A
/// mutated permanent has all abilities of each card and token that represents it." The faces
/// under it are read only in a game with a card that merges, and the abilities granted to it
/// only in one with a card that grants a rule change.
///
/// [CR 702.140e]: https://yawgatog.com/resources/magic-rules/#R702140e
#[inline]
pub(super) fn object_rules<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Rules {
    let mut own = s.definition(slot).rules(t);
    if t.can(Capability::Merges) {
        own = own.union(merged_rules(s, t, slot));
    }
    if t.can(Capability::GrantsRule) {
        own = own.union(granted_rules(s, t, slot));
    }
    own
}

/// The rule changes the abilities granted to the permanent in `slot` make, such as a granted
/// "This creature attacks each combat if able." ([`object_rules`]). Out of line: only a game
/// with a card that grants a rule change comes here.
#[cold]
#[inline(never)]
fn granted_rules<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Rules {
    if s.granted_to(slot) == L::AbilityMask::default() {
        return Rules::NONE;
    }
    s.granted_abilities(t, slot)
        .filter_map(|(_, ability)| t.rule_id(ability.rule()?))
        .fold(Rules::NONE, Rules::with)
}

/// The rule changes the static abilities of the cards under the merged permanent in `slot`
/// make, if it is one and has their abilities ([`object_rules`]). Out of line: only a game with
/// a card that merges comes here.
#[cold]
#[inline(never)]
pub(super) fn merged_rules<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Rules {
    s.merged_faces_now(t, slot)
        .map(|(card, face)| crate::definition::Definition::<L>::of_face(card, face).rules(t))
        .fold(Rules::NONE, Rules::union)
}

pub use super::spell_cost::spell_cost;
pub(crate) use super::spell_cost::{SpellCosts, reduced_spell_cost};

/// The first permanent with a static ability that has a rule change of `kind` govern
/// `player`'s casting the spell `face` would be, if one does and not a resolved effect
/// alone. "Each opponent" and "you" in the ability are read for the permanent's controller
/// after continuous effects
/// (see [CR 109.5](https://yawgatog.com/resources/magic-rules/#R1095)): "For a static ability,
/// this is the current controller of the object it's on."
pub(crate) fn maker<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    kind: RuleKind,
    player: Seat,
    face: &Face,
) -> Option<L::Slot> {
    let of_kind = t.rules_of(kind);
    // A permanent's derived characteristics, its controller among them, are at its place
    // in the battlefield list.
    s.permanents_with_derived()
        .find(|&(slot, d)| {
            let made = player_rules_of(s, t, slot).common(of_kind);
            made.iter().any(|id| {
                let rule = t.rule(id);
                layers::rule_applies(s, t, &rule.players, player, d.controller)
                    && accepts(spells_of(rule), face, 0)
            })
        })
        .map(|(slot, _)| slot)
}
