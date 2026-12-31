//! The arms of [`Filter`]'s evaluator that are read out of line: filters made of other filters
//! and the filters of a few mechanics, moved here so the parent module's match stays small.
//!
//! Implements: CR 115.9b, CR 115.9c, CR 700.6

mod so_far;

use core::cmp::Ordering;
use vellum_card::ability::CounterKeyword;
use vellum_card::{
    Amount, CastingOption, CostKeyword, Face, GraveyardCopy, Objects, PastFact, Players,
    Recipients, Stat, StatValue, Subtype, Words, Zone,
};

use super::attached::{attached, modified};
use super::common::{controlled_by, types_of};
use super::{Evaluate, Filter, graveyard_copy, is_for, own_abilities};
use crate::definition::Definition;
use crate::ids::{Seat, SlotId as _};
use crate::layout::Layout;
use crate::memos::{LinkKind, Met};
use crate::object::{AbilityMask as _, AttackTarget, Object};
use crate::state::State;
use crate::table::GameTable;

use super::shared::{compared, land_types, share_creature_type, shares_creature_type};
pub(crate) use so_far::passes_so_far;

pub use super::shared::{creature_types, subtypes_share_creature_type};

impl<L: Layout> State<L> {
    /// The characteristic used by a stat filter, including the announced X of a spell
    /// on the stack (see [CR 202.3e]): "X is treated as the number chosen for it while
    /// the object is on the stack."
    ///
    /// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
    pub fn filter_stat(&self, t: &GameTable, slot: L::Slot, stat: Stat) -> i64 {
        match stat {
            Stat::ManaValue => i64::try_from(self.mana_value(t, slot)).unwrap_or(i64::MAX),
            Stat::Power => crate::layout::Number::to_i64(self.power(t, slot)),
            Stat::Toughness => crate::layout::Number::to_i64(self.toughness(t, slot)),
            Stat::BasePower => crate::layout::Number::to_i64(self.base_power(t, slot)),
            Stat::BaseToughness => crate::layout::Number::to_i64(self.base_toughness(t, slot)),
            Stat::PowerPlusToughness => self
                .filter_stat(t, slot, Stat::Power)
                .saturating_add(self.filter_stat(t, slot, Stat::Toughness)),
            Stat::PowerParity => self.filter_stat(t, slot, Stat::Power).rem_euclid(2),
        }
    }
}

/// Keep the loop out of the single-filter checks so they need no saved registers for it.
/// Each member gets the original X, even when it exceeds the small layout's range.
#[inline(never)]
pub(super) fn group<L: Layout, const ALL: bool>(
    filters: &[Filter],
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    you: Seat,
    words: &Words,
    wide: u64,
) -> bool {
    // Nearly every group names a type or a controller, which are tested here without the call.
    let passes = |f: &Filter| {
        if let Filter::Types(types) = *f {
            types_of(s, t, slot).intersects(types)
        } else if let Filter::Whose(players) = f {
            let x = u32::try_from(wide).unwrap_or(u32::MAX);
            controlled_by(s, slot, players, you, x)
        } else {
            f.matches_wide(s, t, slot, you, words, wide)
        }
    };
    if ALL {
        filters.iter().all(passes)
    } else {
        filters.iter().any(passes)
    }
}

/// The remaining filters of [`Evaluate::matches_wide`], away from the common tests and loops.
#[inline(never)]
#[allow(clippy::too_many_lines, reason = "one arm per filter")]
pub(super) fn combined<L: Layout>(
    filter: &Filter,
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    you: Seat,
    words: &Words,
    wide: u64,
) -> bool {
    let x = u32::try_from(wide).unwrap_or(u32::MAX);
    match *filter {
        Filter::Stat {
            stat,
            cmp,
            value: value @ (StatValue::Odd | StatValue::Even),
        } => super::parity::parity_holds(s.filter_stat(t, slot, stat), cmp, value),
        // Out of line: most filters compare no stat.
        Filter::Stat { stat, cmp, value } => {
            let limit = match value {
                StatValue::X => i64::try_from(wide).unwrap_or(i64::MAX),
                StatValue::XPlus(n) => {
                    i64::try_from(wide.saturating_add(u64::from(n))).unwrap_or(i64::MAX)
                }
                // A life total or a power can be negative, and its reader passes it as two's complement. See
                // CR 107.1b: "If a calculation or comparison needs to use a negative value, it
                // does so."
                StatValue::TriggeringPower
                | StatValue::Amount(Amount::Life(_) | Amount::Power(_)) => wide.cast_signed(),
                StatValue::BasePower => crate::layout::Number::to_i64(s.base_power(t, slot)),
                StatValue::OwnCounters(kind) => {
                    crate::layout::Number::to_i64(s.counters_of(slot, kind))
                }
                StatValue::ControllerGraveyardCount => {
                    i64::try_from(s.graveyard(s.controller(slot)).len()).unwrap_or(i64::MAX)
                }
                StatValue::Number(_)
                | StatValue::SourcePower
                | StatValue::OwnPower
                | StatValue::Odd
                | StatValue::Even
                | StatValue::Amount(_) => {
                    super::stat_value(value, x, || s.filter_stat(t, slot, Stat::Power))
                }
            };
            cmp.holds_wide(s.filter_stat(t, slot, stat), limit)
        }
        // See CR 702.112b: "Only permanents can be or become renowned." The mark ends with its
        // permanent, so a card elsewhere has none.
        Filter::Goaded => !s.goaders_of(t, slot).is_empty(),
        Filter::Warped => s.is_warped(slot),
        Filter::Foretold => s.is_foretold(slot),
        Filter::Suspended => s.is_suspended(t, slot),
        Filter::HasSuspend => s.has_suspend(t, slot),
        Filter::WasKicked => s.is_kicked_spell(t, slot),
        Filter::HasWarp => s.has_warp(t, slot),
        Filter::HasForetell => s.has_foretell(t, slot),
        Filter::Renowned => s.marks(slot).contains(crate::memos::ObjectMarks::RENOWNED),
        // See CR 123.5: an object keeps its stickers in any public zone.
        Filter::Stickered(kind) => s.is_stickered(slot, kind),
        // See CR 701.60b: "Only permanents can have the suspected designation." The mark
        // ends with its permanent, so a card elsewhere has none.
        Filter::Suspected => s.marks(slot).contains(crate::memos::ObjectMarks::SUSPECTED),
        Filter::Prepared => s.is_prepared(slot) || s.is_prepare_spell(t, slot),
        // See CR 702.95e: a creature that is no longer paired is unpaired, and a card off the
        // battlefield is never paired.
        Filter::Unpaired => s.paired_with(slot).is_none(),
        Filter::GreatestOfController(stat, types) => {
            extreme(s, t, slot, (stat, types, NOTHING), Ordering::Greater, true)
        }
        Filter::GreatestAmong(stat, types, players) => {
            greatest_among(s, t, slot, (stat, types), (players, you))
        }
        Filter::Greatest(stat, types) => {
            extreme(s, t, slot, (stat, types, NOTHING), Ordering::Greater, false)
        }
        Filter::ControllerControls(accepted) => {
            super::counted::controller_controls(s, t, slot, accepted, (you, words, wide))
        }
        Filter::ControllerHasAtMost(most, counted) => {
            super::counted::controller_has_at_most(s, t, slot, (most, counted), (you, words, wide))
        }
        Filter::LeastOfController(stat, types) => {
            extreme(s, t, slot, (stat, types, NOTHING), Ordering::Less, true)
        }
        Filter::Least(stat, among, except) => {
            extreme(s, t, slot, (stat, among, except), Ordering::Less, false)
        }
        Filter::SameNameAsSpellCastThisTurn => s.shares_name_with_cast(t, s.names_of(t, slot)),
        // A commander retains its designation across zone changes (see CR 903.3).
        Filter::SharesCreatureTypeWith(other) if *other == Filter::YOUR_COMMANDER_CARD => s
            .commanders_of(you)
            .any(|p| share_creature_type(s, t, slot, p)),
        Filter::SharesCreatureTypeWith(other) => compared(s, t, other, (you, words, wide), |p| {
            share_creature_type(s, t, slot, p)
        }),
        Filter::SharesColorWithLibraryTop => {
            s.shares_color_with_library_top(t, s.colors(t, slot), you)
        }
        Filter::SharesMostCommonColor => s.colors(t, slot).intersects(s.most_common_colors(t)),
        Filter::SharesColorWithLastSpellCast => {
            s.colors(t, slot).intersects(s.last_spell_colors(t))
        }
        Filter::SharesColorWith(other) => compared(s, t, other, (you, words, wide), |p| {
            s.colors(t, slot).0 & s.colors(t, p).0 != 0
        }),
        Filter::SharesLandTypeWith(other) => {
            let mine = land_types(s, t, slot);
            compared(s, t, other, (you, words, wide), |p| {
                mine.intersects(land_types(s, t, p))
            })
        }
        // A copy was not cast, so it keeps no zone ([`State::cast_from`]).
        Filter::CastFrom(zone) => {
            s.object(slot).zone == Zone::Stack && s.cast_from(slot) == Some(zone)
        }
        Filter::SpellCastOrdinalThisTurn(number) => s.was_nth_cast(t, slot, number),
        Filter::PaidWithManaFrom(types) => s.was_paid_with_mana_from(t, slot, types),
        // See CR 506.5: "A creature is attacking alone if it's attacking but no other creatures are."
        Filter::AttackingAlone => s.is_attacking_alone(slot),
        Filter::AttackingYouOrYourPlaneswalkers => attacks_you_or_yours(s, slot, you),
        Filter::AttackingPlayerOrPlaneswalkers(players) => {
            s.defending_player(slot)
                .is_some_and(|player| super::is_for_x(players, player, you, x))
                && !attacks_a_battle(s, slot)
        }
        // See CR 310.9e: "the player who protects a battle ... means the player who is that
        // battle's protector." The memo ends with its permanent.
        Filter::ProtectedBy(players) => s
            .protector(slot)
            .is_some_and(|player| super::is_for_x(players, player, you, x)),
        Filter::AttackingPlayer(players) => attacks_one_of(s.object(slot), players, you, x),
        Filter::SharesNameWithAnother(other) => {
            super::names::shares_with_another(s, t, slot, other, (you, words, wide))
        }
        // See CR 701.54e: "is on the battlefield under your control and has the Ring-bearer
        // designation." The designation is a player's, so only its own player's control counts.
        Filter::RingBearer(players) => {
            s.object(slot).zone == vellum_card::Zone::Battlefield && {
                let controller = s.controller(slot);
                is_for(players, controller, you) && s.ring_bearer(controller) == Some(slot)
            }
        }
        // See CR 406.3: "Exiled cards are, by default, kept face up and may be examined by any
        // player at any time. Cards “exiled face down” can’t be examined by any player except when
        // instructions allow it." A foretold card is one of those.
        Filter::FaceDown => {
            let o = s.object(slot);
            (o.on_battlefield() || o.zone == Zone::Exile) && o.face().is_face_down()
        }
        // Its name after copies and the effects that set one: a face-down permanent has "no text, no
        // name, no subtypes, and no mana cost" (see CR 708.2a).
        Filter::Nameless => s.object(slot).on_battlefield() && s.permanent_name(t, slot).is_empty(),
        // See CR 702.171b: "Once a permanent has become saddled, it stays saddled until the end
        // of the turn or it leaves the battlefield." The mark ends with its permanent.
        Filter::Saddled => s.marks(slot).contains(crate::memos::ObjectMarks::SADDLED),
        // See CR 120.1: "Objects can deal damage to battles, creatures, planeswalkers, and
        // players." The mark ends with its permanent, so a card elsewhere has none.
        Filter::HasDealtDamage => s.has_dealt_damage(slot),
        Filter::HasDealtCombatDamage => s.has_dealt_combat_damage(slot),
        // The record names the object by its incarnation, so it is no longer of an object that
        // left (see CR 400.7).
        Filter::DealtDamageAsSourceThisTurn => s.was_damage_source(s.object_ref(slot)),
        // The reader passes the permanent that the ability's source is attached to.
        Filter::DealtDamageByMatchingThisTurn(_) if filter.is_dealt_damage_by_host() => {
            linked_to_source(s, slot, LinkKind::Damaged, x)
        }
        // The kinds were read as the damage was dealt and as the blocks were declared, for each
        // player as "you".
        Filter::DealtDamageByMatchingThisTurn(by) => s.has_met(t, slot, Met::DamagedBy(by), you),
        Filter::BlockedOrBlockedByMatchingThisTurn(by) => s.has_met(t, slot, Met::Blocked(by), you),
        Filter::DealtCombatDamageToYouThisTurn => s.combat_damaged(slot).contains(you),
        Filter::DealtDamageToYouThisTurn => {
            !crate::layout::Number::is_zero(s.damage_dealt_to(s.object_ref(slot), you))
        }
        // Counted as each source dealt the damage, whatever became of it since (see CR 608.2i).
        Filter::ControlledByDealtCombatDamageBy { sources, at_least } => {
            s.object(slot).on_battlefield()
                && crate::layout::Number::to_i64(s.combat_damagers(t, sources, s.controller(slot)))
                    >= i64::from(at_least)
        }
        Filter::EnteredSinceYourLastTurnEnded => s.entered_since_turn_of(slot, you),
        Filter::AttackedYouThisTurn => s.has_met(t, slot, Met::AttackedPlayer, you),
        Filter::EnteredUnderYouThisTurn => s.has_met(t, slot, Met::EnteredUnder, you),
        Filter::PutCounterOnThisTurn | Filter::PutPlusOneCounterOnThisTurn => {
            s.was_given_counter(t, slot, *filter, you)
        }
        // X is the value the filter's source chose ([`crate::chosen::ChosenValue::x`]),
        // which its reader passes; zero, no value, passes nothing.
        Filter::Chosen(kind) => crate::chosen::ChosenValue::<L>::of_x(kind, x)
            .is_some_and(|value| has_chosen(s, t, slot, value)),
        // See CR 202.3e, see CR 208.3: X is the chosen number plus one; zero passes nothing.
        // A creature, or a noncreature object off the battlefield with printed power and
        // toughness (such as a Vehicle spell), has power and toughness; other objects have
        // only mana value.
        Filter::ChosenNumberIs(stats) => {
            let has_pt = || {
                s.types(t, slot).contains(vellum_card::Types::CREATURE)
                    || (!s.object(slot).on_battlefield() && {
                        let copiable = s.copiable(slot);
                        copiable.excepted_pt(t).is_some()
                            || (copiable.face(t).power.is_some()
                                && copiable.face(t).toughness.is_some())
                    })
            };
            if matches!(stats, [Stat::PowerParity]) {
                let Some(value @ crate::chosen::ChosenValue::Parity(_)) =
                    crate::chosen::ChosenValue::<L>::of_x(vellum_card::ChosenKind::Parity, x)
                else {
                    return false;
                };
                return has_pt()
                    && value
                        .is_parity_of(s.filter_stat(t, slot, Stat::PowerParity).unsigned_abs());
            }
            let Some(crate::chosen::ChosenValue::Number(chosen)) =
                crate::chosen::ChosenValue::<L>::of_x(vellum_card::ChosenKind::ANY_NUMBER, x)
            else {
                return false;
            };
            let target = i64::from(chosen);
            stats.iter().any(|&stat| match stat {
                Stat::ManaValue => s.filter_stat(t, slot, Stat::ManaValue) == target,
                Stat::Power
                | Stat::Toughness
                | Stat::PowerPlusToughness
                | Stat::BasePower
                | Stat::BaseToughness => has_pt() && s.filter_stat(t, slot, stat) == target,
                Stat::PowerParity => false,
            })
        }
        Filter::Targets { what, only } => spell_targets(s, t, slot, what, only, you, words, x),
        Filter::HasFlashback => printed_flashback(s, t, slot),
        Filter::HasFreerunning => s.has_keyword_cost(t, slot, CostKeyword::Freerunning),
        Filter::HasDisguise => has_casting_ability(s, t, slot, prints_disguise),
        Filter::HasMorph => has_casting_ability(s, t, slot, prints_morph),
        Filter::HasProtection => s.has_any_protection(t, slot),
        Filter::HasPartner => own_abilities::has_partner(s, t, slot),
        Filter::HasDisturb => has_casting_ability(s, t, slot, Face::has_disturb),
        Filter::HasEmbalm => graveyard_copy::has(s, t, slot, GraveyardCopy::Embalm),
        Filter::HasEternalize => graveyard_copy::has(s, t, slot, GraveyardCopy::Eternalize),
        Filter::HasKicker => has_casting_ability(s, t, slot, super::prints_kicker),
        Filter::HasUnearth => own_abilities::has_unearth(s, t, slot),
        Filter::HasLevelUp => own_abilities::has_level_up(s, t, slot),
        Filter::HasModular => own_abilities::has_modular(s, t, slot),
        Filter::HasFading => own_abilities::has_counter_keyword(s, t, slot, CounterKeyword::Fading),
        Filter::HasCumulativeUpkeep => own_abilities::has_cumulative_upkeep(s, t, slot),
        Filter::CommanderKeyword(keyword) => {
            own_abilities::has_commander_keyword(s, t, slot, *keyword)
        }
        Filter::CountersAtLeast(kind, n) => s.counters_of(slot, kind) >= n.into(),
        Filter::HasCycling => super::cycling::has_cycling(s, t, slot),
        Filter::HasMutate => has_casting_ability(s, t, slot, Face::has_mutate),
        // "A spell with cascade": what it prints, or what an effect gave it (see CR 702.85a).
        Filter::HasCascade => {
            has_casting_ability(s, t, slot, Face::has_cascade)
                || s.card_grants(t, slot).any(|g| g.ability(t).is_cascade())
                || s.object(slot).zone == Zone::Stack
                    && (s.marks(slot)).contains(crate::memos::ObjectMarks::SPELL_CASCADE)
        }
        Filter::HasMadness => {
            has_casting_ability(s, t, slot, Face::has_madness) || s.is_given_madness(t, slot)
        }
        Filter::HasAwaken => has_casting_ability(s, t, slot, Face::has_awaken),
        Filter::HasAdventure => s.has_adventure(t, slot),
        Filter::EnchantsCreature => s.enchants_creature(t, slot),
        Filter::DoubleFaced => s.is_double_faced(t, slot),
        Filter::Transformed => s.is_transformed(t, slot),
        // The mark ends with its permanent, and as the next turn begins.
        Filter::ActivatedThisTurn => s
            .marks(slot)
            .contains(crate::memos::ObjectMarks::ACTIVATED_THIS_TURN),
        // X is the card types of the objects the resolution names, which its interpreter passes.
        Filter::SharesCardTypeWith(_) => u32::from(s.types(t, slot).0) & x != 0,
        // Only a spell is modal, never the permanent it becomes.
        Filter::Modal => s.object(slot).zone == Zone::Stack && is_modal(s.definition(slot).face(t)),
        Filter::Historic => historic(s, t, slot),
        Filter::Modified => modified(s, t, slot),
        Filter::Equipped => attached(s, t, slot, Subtype::Equipment, |_| true),
        Filter::EquippedWith(accepted) => attached(s, t, slot, Subtype::Equipment, |equipment| {
            accepted.matches_wide(s, t, equipment, you, words, wide)
        }),
        Filter::Enchanted { ours } => attached(s, t, slot, Subtype::Aura, |aura| {
            !ours || s.controller(aura) == s.controller(slot)
        }),
        Filter::EnchantedByYou => {
            attached(s, t, slot, Subtype::Aura, |aura| s.controller(aura) == you)
        }
        // X is the source as `super::object_as_x` writes it.
        Filter::EnchantedByAnother => attached(s, t, slot, Subtype::Aura, |aura| {
            super::object_as_x(s.object_ref(aura)) != x
        }),
        // X is the colors of the spell the filter is part of, which its reader passes
        // ([`Filter::reads_this_colors`]): conspire's "that each share a color with it" (see
        // CR 702.78a). A colorless spell passes 0, which shares a color with nothing.
        Filter::SharesColorWithThis => u32::from(s.colors(t, slot).0) & x != 0,
        Filter::SharesCreatureTypeWithThis => shares_creature_type(s, t, slot, x),
        // X is the ability's source as `super::object_as_x` writes it.
        Filter::CrewedOrSaddledThisThisTurn => s.mounted(slot, x),
        Filter::CrewedThisThisTurn => s.crewed(slot, x),
        // A target's reader passes what the source is attached to as X for "equipped creature".
        // Only a resolution names another object, and its interpreter reads that itself.
        Filter::InCombatWith(side, Objects::This | Objects::AttachedTo) => {
            s.in_combat_with_x(s.object_ref(slot), side, x)
        }
        Filter::AttackingSameAs(Objects::This | Objects::AttachedTo) => {
            s.attacks_same_as_x(s.object_ref(slot), x)
        }
        Filter::InCombatWith(..)
        | Filter::AttackingSameAs(_)
        // Only the attack trigger that compares two attackers answers it (see CR 508.1b).
        | Filter::AttackingAnotherPlayerThan(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesColorWithObjects(_)
        | Filter::SharesOneOf(..)
        | Filter::SharesColorWithActivationMana
        | Filter::CouldBeTargetedBy(_)
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        // Only a prevention knows whose band it is, and reads that itself.
        | Filter::BandedWithThis
        | Filter::Past(PastFact::DealtDamageByThis | PastFact::DealtDamageToThisThisTurn | PastFact::TappedToPayForThis) => false,
        Filter::WithToxic => s.has_toxic(t, slot),
        Filter::TargetedByAbilityOf(source) => {
            super::targeted_by::targeted_by_ability(s, t, slot, source, you, words, x)
        }
        Filter::NoAbilities => s.has_no_abilities(t, slot),
        Filter::HasActivatedAbility => s.has_activated_ability(t, slot),
        Filter::HasNonManaActivatedAbility => s.has_non_mana_activated_ability(t, slot),
        Filter::HasTapAbility => s.has_tap_ability(t, slot),
        Filter::RepresentedByCard => {
            s.object(slot).zone == Zone::Stack && !s.object(slot).is_token()
        }
        Filter::HasManaAbility => s.has_mana_ability(t, slot),
        Filter::CouldProduceColorless => s.could_produce_colorless(t, slot),
        // X is the slot of the ability's source plus one, which a trigger's matcher passes.
        Filter::CrewedByThisThisTurn => linked_to_source(s, slot, LinkKind::Crewed, x),
        Filter::PutIntoGraveyardThisTurn { from } => s.put_into_graveyard_this_turn(slot, from),
        Filter::ExiledWithCardsNamed(name) => s.exiled_with_cards_named(t, slot, you, name),
        Filter::DiscardedByYouThisTurn => s.discarded_this_turn_by(slot) == Some(you),
        Filter::GraveArrival(arrival) => s.graveyard_arrival_matches(slot, you, arrival),
        Filter::PutIntoGraveyardThisCombat => s.put_into_graveyard_this_combat(slot),
        Filter::BlockedThisTurn => s.blocked_this_turn(slot),
        Filter::CouldHaveAttackedThisTurn => s.could_have_attacked(s.object_ref(slot)),
        Filter::EnlistedThisCombat => s.enlisted_this_combat(s.object_ref(slot)),
        Filter::TurnedUpThisTurn => s.turned_up_this_turn(s.object_ref(slot)),
        Filter::Past(PastFact::WasBlockedThisTurn) => s.was_blocked_this_turn(s.object_ref(slot)),
        Filter::Past(PastFact::AttackedDuringYourLastTurn) => s.attacked_last_turn_of(slot, you),
        Filter::Past(PastFact::BlockedOrBecameBlockedSinceYourLastUpkeep) => {
            s.in_block_since_upkeep(slot, you)
        }
        Filter::DealtDamageByThisThisTurn => linked_to_source(s, slot, LinkKind::Damaged, x),
        Filter::All(_)
        | Filter::AnyOf(_)
        | Filter::Not(_)
        | Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::Colored
        | Filter::ColorNotedInDraft(_)
        | Filter::CreatureTypeNotedInDraft(_)
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Attacking
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::CameUnderControlThisTurn
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::AttackedThisCombat
        | Filter::AttackedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep
        | Filter::WithCounter(_)
        | Filter::Tapped
        | Filter::Token
        | Filter::Commander
        | Filter::NameFirstPrintedIn(_)
        | Filter::Named(_) | Filter::NameNotedInDraft(_)
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::ManaCostHasColor(_)
        | Filter::HasPhyrexianMana
        | Filter::Keywords(_)
        | Filter::SameNameAs(_)
        | Filter::SameNameAsSplicedOnto(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::OneOf(_)
        | Filter::CreatedWithThis
        | Filter::InZone(_) => unreachable!("handled by matches_wide"),
    }
}

/// Whether `object` is attacking one of `players` as `you` names them, with `x` the player its
/// reader passes ([`super::enchanted_as_x`]) for [`Players::Enchanted`], and not a planeswalker or a
/// battle (see [CR 508.1b]): each attacker attacks a "player, planeswalker, or battle". One whose
/// planeswalker or battle was removed from combat attacks no player (see [CR 506.4c]): "It
/// continues to be an attacking creature, although it is not attacking any player, planeswalker,
/// or battle."
///
/// [CR 506.4c]: https://yawgatog.com/resources/magic-rules/#R5064c
/// [CR 508.1b]: https://yawgatog.com/resources/magic-rules/#R5081b
#[cold]
#[inline(never)]
pub fn attacks_one_of<L: Layout>(object: &Object<L>, players: &Players, you: Seat, x: u32) -> bool {
    matches!(object.attack_target(), Some(AttackTarget::Player(player)) if super::is_for_x(players, player, you, x))
}

/// Whether the creature in `slot` is attacking `you` or a planeswalker `you` control (see
/// [CR 508.1b]): each attacker attacks a "player, planeswalker, or battle", and a battle you
/// protect is neither you nor a planeswalker you control.
///
/// [CR 508.1b]: https://yawgatog.com/resources/magic-rules/#R5081b
#[cold]
#[inline(never)]
fn attacks_you_or_yours<L: Layout>(s: &State<L>, slot: L::Slot, you: Seat) -> bool {
    s.defending_player(slot) == Some(you) && !attacks_a_battle(s, slot)
}

/// Whether the creature in `slot` is attacking a battle, whose protector is its defending player
/// (see CR 508.5) though it attacks neither that player nor a planeswalker.
fn attacks_a_battle<L: Layout>(s: &State<L>, slot: L::Slot) -> bool {
    matches!(
        s.object(slot).attack_target(),
        Some(AttackTarget::Battle(_))
    )
}

/// Whether the permanent in `slot` remembers the object in the slot that `x` is one more than,
/// the source of the ability whose filter this is ([`super::source_as_x`]), as `kind` says.
#[cold]
#[inline(never)]
fn linked_to_source<L: Layout>(s: &State<L>, slot: L::Slot, kind: LinkKind, x: u32) -> bool {
    x.checked_sub(1)
        .and_then(|index| usize::try_from(index).ok())
        .is_some_and(|index| {
            let source = s.object_ref(L::Slot::from_index(index));
            s.linked(kind, source).contains(slot)
        })
}

/// No card type is left out of the permanents that [`extreme`] compares.
const NOTHING: vellum_card::Types = vellum_card::Types::NONE;

/// Whether the permanent in `slot` is one of `types` that one of `players`, as `you` names them,
/// controls, and no other such permanent has a greater `stat` ([`Filter::GreatestAmong`]). What
/// different players control is compared together. Out of line: only a game with such a card
/// comes here.
#[cold]
#[inline(never)]
fn greatest_among<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    (stat, types): (Stat, vellum_card::Types),
    (players, you): (&Players, Seat),
) -> bool {
    let compared = |slot: L::Slot| {
        s.object(slot).on_battlefield()
            && s.derived(slot).types.intersects(types)
            && is_for(players, s.controller(slot), you)
    };
    compared(slot) && {
        let value = s.filter_stat(t, slot, stat);
        (s.battlefield().iter())
            .all(|&other| !compared(other) || s.filter_stat(t, other, stat) <= value)
    }
}

/// Whether the permanent in `slot` is one of `types`, and none of the types `except`, whose `stat`
/// no other such permanent is `beyond`: greater, for [`Filter::Greatest`] and [`Filter::GreatestOfController`], or
/// less, for [`Filter::Least`] and [`Filter::LeastOfController`], by the layer results as they stand. With `controllers`,
/// only what its own controller controls is compared. A "dies" trigger asks before the creature moves (see [CR 603.10a]), so
/// it is still among the creatures it is compared with, as are those that die with it. Out of
/// line: only a game with such a card comes here.
///
/// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
#[cold]
#[inline(never)]
fn extreme<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    (stat, types, except): (Stat, vellum_card::Types, vellum_card::Types),
    beyond: Ordering,
    controllers: bool,
) -> bool {
    let compared = |slot: L::Slot| {
        s.object(slot).on_battlefield() && {
            let has = s.derived(slot).types;
            has.intersects(types) && !has.intersects(except)
        }
    };
    if !compared(slot) {
        return false;
    }
    let (controller, value) = (s.controller(slot), s.filter_stat(t, slot, stat));
    s.battlefield().iter().all(|&other| {
        !compared(other)
            || (controllers && s.controller(other) != controller)
            || s.filter_stat(t, other, stat).cmp(&value) != beyond
    })
}

/// Whether the spell or ability in `slot` targets what `what` names ([CR 115.9b]): "An object
/// that looks for a '[spell or ability] that targets [something]' checks the current state of
/// that spell or ability's targets. If an object it targets is still in the zone it's
/// expected to be in or a player it targets is still in the game, that target's current
/// information is used, even if it's not currently legal for that spell or ability. If an
/// object it targets is no longer in the zone it's expected to be in or a player it targets is
/// no longer in the game, that target is ignored; its last known information is not used."
///
/// With `only` ([CR 115.9c]): "An object that looks for a '[spell or ability] that targets
/// only [something]' checks the number of different objects or players that were chosen as
/// targets of that spell or ability when it was put on the stack (as modified by effects that
/// changed those targets), not the number of those objects or players that are currently legal
/// targets. If that number is one (even if the spell or ability targets that object or player
/// multiple times), the current state of that spell or ability's target is checked as
/// described in rule 115.9b."
///
/// The reader passes the slot of the filter's source plus one as `x`, for "this creature";
/// with `x` 0 there is no source and nothing is "this". A resolving spell has lost its entry on
/// the stack, so all it can say is whether it targets "this" ([`State::resolving_spell_targets`]),
/// in a game where a replacement of damage asks. Out of line: only a game with such a filter comes here.
///
/// [CR 115.9b]: https://yawgatog.com/resources/magic-rules/#R1159b
/// [CR 115.9c]: https://yawgatog.com/resources/magic-rules/#R1159c
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn spell_targets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    what: &Recipients,
    only: bool,
    you: Seat,
    words: &Words,
    x: u32,
) -> bool {
    let spell = s.object_ref(slot);
    let Some(entry) = s.spell(spell).and_then(|spell| s.spell_entry(spell)) else {
        return !only
            && matches!(what, Recipients::Permanents(Objects::This))
            && x.checked_sub(1)
                .and_then(|index| usize::try_from(index).ok())
                .and_then(L::Slot::try_from_index)
                .is_some_and(|source| s.resolving_spell_targets(spell, s.object_ref(source)));
    };
    let targets = crate::layout::Queue::as_slice(&entry.targets);
    targets_match(s, t, targets, what, only, you, words, x)
}

/// Whether a spell or ability whose chosen targets are `targets` targets what `what` names,
/// read as [`Filter::Targets`] is: [`spell_targets`] for a spell on the stack, and for a
/// spell whose targets are still being chosen, the ones it would have.
#[allow(clippy::too_many_arguments)]
pub fn targets_match<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    targets: &[crate::stack::Target<L>],
    what: &Recipients,
    only: bool,
    you: Seat,
    words: &Words,
    x: u32,
) -> bool {
    if only {
        // A target chosen for two instances of the word "target" is one target here.
        let mut first = targets
            .iter()
            .map(|target| (target.as_object(), target.as_player(), target.as_ability()));
        let Some(one) = first.next() else {
            return false;
        };
        if first.any(|other| other != one) {
            return false;
        }
    }
    targets
        .iter()
        .any(|&target| targeted_is(s, t, target, what, you, words, x))
}

/// Whether one chosen target is what `what` names, read as [`spell_targets`] says.
fn targeted_is<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    target: crate::stack::Target<L>,
    what: &Recipients,
    you: Seat,
    words: &Words,
    x: u32,
) -> bool {
    let (players, objects) = match what {
        Recipients::Players(players) => (Some(players), None),
        Recipients::Permanents(objects) => (None, Some(objects)),
        Recipients::Both(players, objects) => (Some(players), Some(objects)),
        Recipients::AttackedBy(_)
        | Recipients::PlayersWho(..)
        | Recipients::RandomOpponent
        | Recipients::TargetAndCreatures(_) => (None, None),
    };
    let source = x
        .checked_sub(1)
        .and_then(|index| usize::try_from(index).ok());
    if let Some(object) = target.as_object() {
        if !s.is_current(object) {
            return false;
        }
        let Some(objects) = objects else {
            return false;
        };
        let is_source = source.is_some_and(|index| object.slot.index() == index);
        // "A single creature other than [this]" is every one of a set but the source.
        let (objects, other) = if let Objects::Other(of) = objects {
            (*of, true)
        } else {
            (objects, false)
        };
        if let Objects::All { zone, filter } = objects {
            return !(other && is_source)
                && s.object(object.slot).zone == *zone
                && filter.matches(s, t, object.slot, you, words);
        }
        return matches!(objects, Objects::This) && is_source;
    }
    if target.as_ability().is_some() {
        return super::aimed::is_named(s, t, target, objects, you, words, x);
    }
    match (target.as_player(), players) {
        (Some(player), Some(Players::Enchanted)) => {
            s.players().contains(player)
                && source
                    .and_then(L::Slot::try_from_index)
                    .is_some_and(|slot| s.object(slot).enchanted_player() == Some(player))
        }
        (Some(player), Some(players)) => {
            s.players().contains(player) && is_for(players, player, you)
        }
        _ => false,
    }
}

/// Whether a spell cast as `face` is modal (see [CR 700.2]): "A spell or ability is modal if it has
/// two or more options in a bulleted list preceded by instructions for a player to choose a
/// number of those options, such as “Choose one —.”"
///
/// [CR 700.2]: https://yawgatog.com/resources/magic-rules/#R7002
pub(super) fn is_modal(face: &Face) -> bool {
    (face.abilities.iter()).any(|ability| {
        ability.kind() == vellum_card::AbilityKind::Spell && ability.modes().is_some()
    })
}

/// Whether the object in `slot`, in any zone, is historic ([CR 700.6]): "The term historic refers
/// to an object that has the legendary supertype, the artifact card type, or the Saga subtype."
/// Each is read as the object has it now, so a creature an effect made an artifact is historic.
///
/// [CR 700.6]: https://yawgatog.com/resources/magic-rules/#R7006
fn historic<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    Filter::is_historic(s.types(t, slot), s.supertypes(t, slot), || {
        s.has_subtype(t, slot, Subtype::Saga)
    })
}

/// Whether `face` is historic as printed ([`historic`]).
pub(super) fn prints_historic(face: &Face) -> bool {
    Filter::is_historic(face.types, face.supertypes, || {
        face.subtypes.read(&Words::NONE).contains(Subtype::Saga)
    })
}

/// Whether the object in `slot` has the chosen `value` (see [CR 607.2d]): "The second ability
/// refers only to a choice made as a result of the first ability." Its characteristics are
/// read as [`Filter::Types`], [`Filter::ColorWords`] and [`Filter::SubtypeWord`] read them: a
/// permanent's after the layers, anything else's as it is where it is.
///
/// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
#[cold]
#[inline(never)]
fn has_chosen<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    value: crate::chosen::ChosenValue<L>,
) -> bool {
    if let crate::chosen::ChosenValue::Parity(_) = value {
        return value.is_parity_of(s.mana_value(t, slot));
    }
    let subtypes = creature_types(s, t, slot);
    value.is_of(t, s.types(t, slot), s.colors(t, slot), subtypes)
}

/// Whether the card in `slot` has a printed flashback ability (see [CR 702.34a]): "Flashback
/// appears on some instants and sorceries." A token is no card, and a card exiled face down
/// has no characteristics to read (see [CR 406.3]).
///
/// [CR 702.34a]: https://yawgatog.com/resources/magic-rules/#R70234a
/// [CR 406.3]: https://yawgatog.com/resources/magic-rules/#R4063
#[cold]
#[inline(never)]
pub(crate) fn printed_flashback<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let object = s.object(slot);
    !object.is_token()
        && !object.face().is_face_down()
        && prints_flashback(t.def(s.card(slot)).front())
}

/// Whether `prints` holds of `front` or, on a split card, of the other half, `back` (see CR 709.4c).
#[inline]
pub(super) fn on_either(front: &Face, back: Option<&Face>, prints: fn(&Face) -> bool) -> bool {
    prints(front) || back.is_some_and(prints)
}

/// Whether `face` prints a flashback cost.
pub(super) fn prints_flashback(face: &Face) -> bool {
    (face.casting.iter()).any(|option| {
        matches!(
            option,
            CastingOption::Flashback { .. } | CastingOption::FlashbackMinX { .. }
        )
    })
}

/// Whether the object in `slot` has the casting ability that `prints` finds on a face, disguise
/// ([`Filter::HasDisguise`]), disturb ([`Filter::HasDisturb`]), kicker ([`Filter::HasKicker`]),
/// mutate ([`Filter::HasMutate`]) or awaken ([`Filter::HasAwaken`]): the face that is up, or one
/// merged under it, prints it, and no effect took all the permanent's abilities away. A face-down
/// object has none (see [CR 708.2a]): it is a creature "with no text". Out of line: only a game
/// with a card that asks comes here.
///
/// [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
#[cold]
#[inline(never)]
pub(super) fn has_casting_ability<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    prints: fn(&Face) -> bool,
) -> bool {
    let object = s.object(slot);
    if object.face().is_face_down()
        || (object.on_battlefield() && { s.derived(slot).lost }.beyond_mana())
    {
        return false;
    }
    // Exchanged text took the place of what its face prints.
    (s.exchanged_text(slot).is_none() && prints(s.definition(slot).face(t)))
        || (s.merged_faces_now(t, slot))
            .any(|(card, face)| prints(Definition::<L>::of_face(card, face).face(t)))
}

/// Whether `face` prints a disguise cost.
pub(super) fn prints_disguise(face: &Face) -> bool {
    (face.casting.iter()).any(|option| {
        matches!(
            option,
            CastingOption::Disguise(_) | CastingOption::DisguiseReduced { .. }
        )
    })
}

/// Whether `face` prints a morph or megamorph cost (see CR 702.37a, see CR 702.37b).
pub(super) fn prints_morph(face: &Face) -> bool {
    (face.casting.iter()).any(|option| {
        matches!(
            option,
            CastingOption::Morph(_) | CastingOption::Megamorph(_)
        )
    })
}
