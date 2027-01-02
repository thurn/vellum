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

use vellum_card::{Amount, Comparison, Condition, Governed, Objects, Players};
use vellum_kernel::query::Copiable;

use crate::card::{Face, Words};
use crate::combat::attackable;
use crate::continuous::layers;
use crate::filter::{Evaluate, Filter};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleId, RuleKind, Rules, State};
use crate::table::{Capability, GameTable};

pub(super) mod among;
mod blocking;
mod cast_limit;
pub(crate) mod color_as;
mod composed;
mod conditions;
mod counter;
mod crews;
mod equip;
mod graveyard_targets;
pub(crate) mod groups;
mod hexproof;
mod ignored;
mod kept;
mod legends;
mod lethal;
mod library_search;
mod locks;
mod makers;
mod more_blocks;
pub(super) mod named;
mod opponent_rules;
mod own_triggers;
mod permanent_rules;
mod player;
mod player_targets;
mod power_up;
mod sacrifice;
mod skips;
mod spelled;
mod spells_of;
mod spend;
mod stations;
mod stays_tapped;
mod suspicion;
mod targets_only;
mod umbra;
mod untap_ban;
mod worded;
mod zone;

use composed::accepts_composed;
pub(crate) use conditions::maker_of;
pub(super) use conditions::{
    any_maker_holds, in_a_scene, own_condition_holds, own_condition_holds_against,
};
use spells_of::spells_of;

pub(crate) use blocking::{can_block_any_number, cant_block};
pub(crate) use cast_limit::{
    BarredXs, CastProbe, accepts_free, least_allowed_x, prohibited_x_values, prohibits_cast_at_x,
    raised_least_x, total_after,
};
pub(crate) use counter::{cant_be_countered, protects_abilities};
pub(crate) use crews::cant_crew;
pub use crews::crew_power;
pub(crate) use equip::{
    equip_begun, equips_as_instant, may_decline_free_equip, may_prefer_equip_cost, pays_nothing,
};
pub(crate) use graveyard_targets::{cant_target_on_battlefield, targetable_in_graveyards};
pub use hexproof::ward_never_triggers;
pub(crate) use hexproof::{ignores_hexproof, ignores_opponent_hexproof, ignores_shroud};
pub(super) use ignored::unignored;
pub(crate) use kept::{cant_be_enchanted, cant_gain_control, obtainable};
pub(crate) use legends::exempt_legends;
pub(crate) use lethal::judged_by_power;
pub use lethal::lethal_total;
pub(crate) use library_search::{cant_search, search_controllers};
pub(crate) use locks::{
    Lock, asks_each_ability, bans_ability, card_mana_locked, loyalty_prohibited, mana_locked,
    prohibitions, simple_lock_types, unprohibited,
};
pub(crate) use makers::{
    each_maker, library_makers, makers, permissions, unused_ability, unused_by,
    unused_library_maker, unused_library_makers, unused_this_turn,
};
pub(crate) use more_blocks::{more_blocks, most_blocks, multiple_blocks_possible};
pub(crate) use named::plays_a_prohibited_name;
use opponent_rules::cant_search_own_library;
pub(crate) use opponent_rules::{
    Qualities, Targeting, asks_what_targets, cant_cause_discard, cant_cause_sacrifice,
    without_untargetable,
};
pub(crate) use own_triggers::without_protected_tokens;
pub use permanent_rules::loyalty_as_instant;
pub(crate) use permanent_rules::{
    attackers_allowed, boasts_again, cant_get_counters, costs_a_barred_counter, count_loyalty,
    counter_limit, counter_limits, entering_cant_get_counters, loyalty_again, loyalty_begun_again,
    may_be_attached_to, may_join_auras, permanent_cant_get_counters,
    permanent_cant_remove_counters, tap_abilities_banned, too_new_to_tap,
};
use player::player_rules_of;
pub use player::{
    cant_gain_life, keeps_unspent_mana, maximum_hand, protected_from_everything,
    protected_from_opponents,
};
pub(crate) use player::{
    damage_takes_life, draws_allowed, exhaust_begun, exhausts_again, graveyard_ability_begun,
    life_can_fall, life_can_rise, limits_draws, on_any_turn, player_protection_maker,
    player_rule_any, protected_from, protection_giver, settle_for_draws, started_protections,
    unspent_mana,
};
pub(crate) use player_targets::{filter_player_targets, player_targeting_blocked};
pub(crate) use power_up::{power_up_activated, power_up_open};
pub(crate) use sacrifice::{
    cant_be_sacrificed, cant_sacrifice_to_pay, cant_turn_face_up, payment_restricted, sacrificable,
    says_of_itself,
};
pub(crate) use skips::skips;
pub(crate) use spelled::Spelled;
pub(crate) use spend::spends_on_ability;
pub use spend::{SpendsToActivate, spends_to_activate};
pub(crate) use spend::{as_paid, spends_for_anything, unpaid};
pub use stations::{StationsBy, stations_by, stations_by_now};
pub use stays_tapped::stays_tapped_in_untap;
pub(crate) use stays_tapped::{static_untap_lock, untap_lock_apart};
pub(crate) use suspicion::cant_become_suspected;
pub(crate) use targets_only::can_target_only;
pub(crate) use umbra::umbra_armors;
pub(crate) use untap_ban::cant_untap;
use worded::accepts_by_any_maker;
pub(crate) use worded::any_accepts;
pub(crate) use zone::{
    graveyard_to_play, may_use, played_from, plays_as_held, prohibits_cast_from_zone,
    prohibits_copy, prohibits_entry_move, prohibits_land_from_zone, prohibits_play_land_from_zone,
    usable_permissions, zone_for,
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
    // "Can't play it", of that very card.
    if s.is_barred_from_play(slot) {
        return true;
    }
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
        cast_limit::prohibits_cast_valued(s, t, player, (slot, face), valued, min_x(), probe)
    }) || (!named.is_empty()
        && named::casts_a_prohibited_name(s, t, named, player, (slot, spell())))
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
            || if s.changes_text() {
                accepts_by_any_maker(s, t, player, in_force, &|id, words| {
                    accepts_through(spells_of(t.rule(id)), face, None, 0, words)
                })
            } else {
                governs_a_cast_of(s, t, player, in_force, face)
            })
}

/// Whether one of `rules`, which govern casting, governs casting the spell `face` would be.
/// Out of line: a check comes here only while a rule change of its kind that reads a filter
/// is in force, and inlined it keeps the timing of every spell from being inlined into the
/// casting options (the rollout benchmark counts 0.75% more instructions with it inline).
#[inline(never)]
fn governs_a_cast_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    rules: Rules,
    face: &Face,
) -> bool {
    rules.iter().any(|id| {
        let spells = spells_of(t.rule(id));
        if crate::interpret::keyword::next_spell::names_chosen_creature_type(spells) {
            s.player_rule_numbers(player, id).any(|number| {
                crate::interpret::keyword::next_spell::chosen_type_of_mark(number).is_some_and(
                    |chosen| accepts_with_chosen_type(t, spells, face, None, 0, chosen),
                )
            })
        } else {
            accepts(spells, face, 0)
        }
    })
}

/// Like [`accepts_spelled`], resolving [`Filter::Chosen(ChosenKind::CreatureType)`] against
/// `chosen_type`, the game's creature type number carried by a flash mark.
pub(crate) fn accepts_with_chosen_type(
    t: &GameTable,
    filter: Filter,
    face: &Face,
    spelled: Option<&Spelled>,
    x: u64,
    chosen_type: u8,
) -> bool {
    if filter == Filter::Chosen(vellum_card::ChosenKind::CreatureType) {
        let (types, subtypes) = spelled.map_or_else(
            || {
                (
                    face.types,
                    t.subtypes().of(face.subtypes.read(&Words::NONE)),
                )
            },
            |spelled| (spelled.types, spelled.subtypes),
        );
        vellum_kernel::chosen::ChosenValue::<vellum_kernel::layout::Small>::CreatureType(Some(
            chosen_type,
        ))
        .is_of(
            t,
            types,
            spelled.map_or_else(|| face.defined_colors(), |c| c.colors),
            subtypes,
        )
    } else if let Filter::All(parts) = filter {
        parts
            .iter()
            .all(|&part| accepts_with_chosen_type(t, part, face, spelled, x, chosen_type))
    } else {
        accepts_spelled(filter, face, spelled, x)
    }
}

/// Whether a spell with `face` passes a filter of its own characteristics. `x` is the
/// announced X for a spell on the stack, including while probing the cost of a cast. The
/// card table admits only these filters (`vellum_kernel`'s `rule_changes::RuleKind::of`). The
/// filter's words read as printed ([`accepts_through`] takes text changes).
#[inline]
pub(crate) fn accepts(filter: Filter, face: &Face, x: u64) -> bool {
    accepts_face(filter, face, x, &Words::NONE)
}

#[inline]
fn accepts_face(filter: Filter, face: &Face, x: u64, words: &Words) -> bool {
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
        | Filter::ColorNotedInDraft(_)
        | Filter::CreatureTypeNotedInDraft(_)
        | Filter::CreatureTypeCountAtLeast(_)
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
        | Filter::NameFirstPrintedIn(_)
        | Filter::Named(_)
        | Filter::NameNotedInDraft(_)
        | Filter::Stat { .. }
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
        | Filter::Not(_)
        | Filter::All(_)
        | Filter::AnyOf(_)
        | Filter::InZone(_)) => accepts_composed(filter, face, None, x, words),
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
    accepts_through(filter, face, spelled, x, &Words::NONE)
}

/// [`accepts`] of the spell that `player` would cast, or the land face they would play, as `face`
/// of the card in `slot`, for a permission or offer that asks what kind of spell or land that is:
/// "those alternative characteristics replace the object’s characteristics prior to determining
/// whether the player may begin to cast it" (see [CR 601.3e](https://yawgatog.com/resources/magic-rules/#R6013e)).
/// So it also has what an effect that reaches outside the battlefield gives it, as "all spells
/// are the chosen color in addition to their other colors" or "land cards you own that aren't on
/// the battlefield are Deserts in addition to their other types" does (see
/// [CR 712.9](https://yawgatog.com/resources/magic-rules/#R7129) for choosing a modal land's face).
#[inline]
pub(crate) fn accepts_cast<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    filter: Filter,
    face: &Face,
    x: u64,
) -> bool {
    let spelled = Spelled::proposed(s, t, player, slot, face);
    accepts_through(filter, face, spelled.as_ref(), x, &Words::NONE)
}

/// [`accepts_spelled`], with the filter's color words and subtypes read through `words`, the text
/// changes on the permanent, spell or effect that says it.
#[inline]
pub(crate) fn accepts_through(
    filter: Filter,
    face: &Face,
    spelled: Option<&Spelled>,
    x: u64,
    words: &Words,
) -> bool {
    match spelled {
        None => accepts_face(filter, face, x, words),
        Some(_) => accepts_composed(filter, face, spelled, x, words),
    }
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
    let has_target = (s.defending_players()).any(|player| {
        may_face(player) && attackable::may_attack_player_or_walker(s, t, barred, player)
    }) || (!barred.players_only
        && !barred.unattackable().is_empty()
        && attackable::battle_left(s, barred, may_face));
    restricted_by_an_effect(s, slot, of_kind)
        || !has_target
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
        return Some(crate::decision::Refusal::CantAttack { by: None });
    }
    let barred = attackable::barred_by_permanents(s, t, slot);
    if !barred.is_empty() && cant_attack(s, t, slot) {
        // Name a direction limit only when such limits alone leave no opponent to attack.
        let by = crate::combat::direction::limit(s, t, slot)
            .filter(|limit| limit.everyone)
            .and_then(|limit| s.permanent(s.object_ref(limit.by[0])));
        return Some(crate::decision::Refusal::CantAttack { by });
    }
    let of_kind = t.rules_of(RuleKind::CantAttack);
    if of_kind.is_empty() {
        return None;
    }
    if restricted_by_an_effect(s, slot, of_kind)
        || super::combat_rules::attached_ban(s, t, slot, of_kind)
    {
        return Some(crate::decision::Refusal::CantAttack { by: None });
    }
    let own = object_rules(s, t, slot).common(of_kind);
    let mut reason = None;
    for defending in s.defending_players().in_seat_order() {
        let against = own.iter().find_map(|id| {
            (bans_itself(t.rule(id).what)
                && own_condition_holds_against(s, t, slot, id, Some(defending)))
            .then(|| match defender_needs(t, id) {
                Some(word) => crate::decision::Refusal::DefenderNeeds(word.read(&s.words_of(slot))),
                None => crate::decision::Refusal::CantAttack { by: None },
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
/// The effect names the creature it targeted, so it follows that creature to a new controller. Or it
/// names the creatures that its controller still can declare ([`among`]).
pub(super) fn restricted_by_an_effect<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    rules: Rules,
) -> bool {
    !rules.is_empty()
        && (!(s.effect_rules_on(s.object_ref(slot)))
            .common(rules)
            .is_empty()
            || among::leaves_out(s, slot, rules))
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
/// "This creature attacks each combat if able." ([`object_rules`]). Out of line: few games do.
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
/// make, if it has their abilities ([`object_rules`]). Out of line: only for cards that merge.
#[cold]
#[inline(never)]
pub(super) fn merged_rules<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Rules {
    // No change of a rule is a mana ability.
    if s.lost_beyond_mana(slot) {
        return Rules::NONE;
    }
    s.merged_faces_now(t, slot)
        .map(|(card, face)| crate::definition::Definition::<L>::of_face(card, face).rules(t))
        .fold(Rules::NONE, Rules::union)
}

pub use super::spell_cost::spell_cost;
pub(crate) use super::spell_cost::{Less, SpellCosts, reduced_spell_cost};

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
                layers::rule_of_permanent_applies(s, t, &rule.players, player, (slot, d.controller))
                    && accepts_through(spells_of(rule), face, None, 0, &s.words_of(slot))
            })
        })
        .map(|(slot, _)| slot)
}
