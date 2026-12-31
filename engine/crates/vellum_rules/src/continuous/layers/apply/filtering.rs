//! Evaluates filters against the results of the layers applied so far.
//!
//! Implements: none. Filter evaluation for the layer effects in the parent module.

use vellum_card::{ChosenKind, Stat, StatValue, Subtype, Types};
use vellum_kernel::derive::Rederive;
use vellum_kernel::static_ability;

use super::Reader;
use super::host_quality::shares_with_host;
use crate::continuous::layers::player_rules::attacked_by;
use crate::filter::{self, Filter};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Characteristics, Tracker, Zone};
use crate::table::GameTable;

mod counts;
pub(super) use counts::{
    chosen_color_most_common, count_attached, count_by_hosts_attack, count_counters, count_kin,
    count_named_as_exiled, count_namesakes, count_others, count_others_counters, count_permanents,
    devotion, greatest_mana_value, most_common_colors, party,
};

/// The player the permanent with the ability chose, if it has chosen one.
pub(super) fn chosen_by<L: Layout>(s: &Rederive<'_, L>, by: Reader) -> Option<crate::ids::Seat> {
    by.at.and_then(|at| s.chosen_player(s.battlefield()[at]))
}

/// Whether the permanent at battlefield position `i` passes `filter` using the layer results so
/// far. Layers do not change tapped status or mana value, so those are read from the object.
#[allow(clippy::too_many_lines, reason = "one arm per filter")]
pub(super) fn passes<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    filter: Filter,
    i: usize,
    by: Reader,
) -> bool {
    let d = &s.rows()[i];
    match filter {
        Filter::Any => true,
        Filter::Types(types) => d.types.intersects(types),
        Filter::Supertypes(supertypes) => d.supertypes.intersects(supertypes),
        Filter::Historic => Filter::is_historic(d.types, d.supertypes, || {
            d.subtypes.contains(t.subtypes(), Subtype::Saga)
        }),
        Filter::SubtypeWord(word) => d.subtypes.contains(t.subtypes(), word.read(&by.words)),
        Filter::ColorWords(colors) => d.colors.intersects(colors.read(&by.words)),
        Filter::Colorless => d.colors.is_empty(),
        // Only a spell's cost reads the colors, and a permanent is no modal or nth spell.
        Filter::SharesColorWithThis
        | Filter::HasFlashback
        | Filter::HasFreerunning
        | Filter::Modal
        | Filter::PaidWithManaFrom(_)
        | Filter::SpellCastOrdinalThisTurn(_)
        | Filter::CastFrom(_) => false,
        // Every change of the top card makes the layers' results stale.
        Filter::SharesColorWithLibraryTop => s.shares_color_with_library_top(t, d.colors, by.you),
        Filter::SharesMostCommonColor => d.colors.intersects(counts::most_common_colors(s)),
        Filter::Colored => !d.colors.is_empty(),
        Filter::ColorNotedInDraft(card) => d.colors.intersects(t.draft_notes(by.you, card).colors),
        // The types that layer 4 left it (see CR 613.1d), so a changeling has any noted one.
        Filter::CreatureTypeNotedInDraft(card) => t.noted_draft_type(by.you, card, d.subtypes),
        Filter::CreatureTypeCountAtLeast(n) => d.subtypes.has_creature_types(t.subtypes(), n),
        Filter::SharesColorWithObjects(vellum_card::Objects::AttachedTo)
        | Filter::SharesCreatureTypeWithObjects(vellum_card::Objects::AttachedTo) => {
            shares_with_host(s, t, filter, d, by)
        }
        Filter::Multicolored => d.colors.is_multicolored(),
        Filter::ColorCount(n) => d.colors.0.count_ones() == u32::from(n),
        // Noted as the permanent entered, and forgotten as the next turn begins.
        Filter::EnteredThisTurn => s.tracked(Tracker::EnteredThisTurn, s.battlefield()[i]),
        Filter::CameUnderControlThisTurn => s.came_under_control_this_turn(s.battlefield()[i]),
        // Noted as the spell resolved, and forgotten as the next turn begins.
        Filter::CastThisTurnByYou => s.cast_this_turn_by(s.battlefield()[i], by.you),
        // Noted as the attack was declared, and forgotten as the next turn begins or the permanent
        // leaves. One put onto the battlefield attacking was never declared (see CR 508.4).
        Filter::AttackedThisTurn => s.tracked(Tracker::AttackedThisTurn, s.battlefield()[i]),
        Filter::PutCounterOnThisTurn | Filter::PutPlusOneCounterOnThisTurn => {
            s.was_given_counter(t, s.battlefield()[i], filter, by.you)
        }
        Filter::Whose(vellum_card::Players::Chosen) => chosen_by(s, by) == Some(d.controller),
        Filter::Owned(vellum_card::Players::Chosen) => {
            let owner = s.object(s.battlefield()[i]).owner();
            owner.is_some() && chosen_by(s, by) == owner
        }
        // "Creatures enchanted player controls" (see CR 303.4b), read as attacking them is below.
        Filter::Whose(vellum_card::Players::Enchanted) => (by.at).is_some_and(|at| {
            s.object(s.battlefield()[at]).enchanted_player() == Some(d.controller)
        }),
        // "Forests defending player controls": of the player that the permanent with the ability
        // attacks (see CR 508.5), by the controllers layer 2 has settled.
        Filter::Whose(vellum_card::Players::DefendingPlayer) => {
            let controller =
                |slot| (s.battlefield_position(slot)).map(|at| s.rows()[at].controller);
            by.at.is_some_and(|at| {
                attacked_by(s, s.battlefield()[at], &controller) == Some(d.controller)
            })
        }
        // "Creatures controlled by players who chose war", by the permanent with the ability.
        Filter::Whose(&vellum_card::Players::WhoChose(place)) => (by.at).is_some_and(|at| {
            s.who_chose(t, s.battlefield()[at], place)
                .contains(d.controller)
        }),
        Filter::Whose(players) if *players == vellum_card::phrases::ACTIVE_PLAYER => {
            d.controller == s.turn().active()
        }
        Filter::Whose(players) => filter::is_for(players, d.controller, by.you),
        Filter::Owned(players) => (s.object(s.battlefield()[i]).owner())
            .is_some_and(|o| filter::is_for(players, o, by.you)),
        Filter::OwnedByController => {
            (s.object(s.battlefield()[i]).owner()).is_none_or(|owner| owner == d.controller)
        }
        Filter::Tapped => s.object(s.battlefield()[i]).is_tapped(),
        Filter::Attacking => s.object(s.battlefield()[i]).is_attacking(),
        Filter::AttackingPlayer(players) => {
            // "Creatures attacking enchanted player" (see CR 303.4b): the Aura is the permanent
            // with the ability, and attaching it to another player makes the results stale.
            // "Creatures attacking the last chosen player" (see CR 607.2d) reads the choice in the
            // same way, and a new choice makes the results stale.
            let x = if matches!(players, vellum_card::Players::Enchanted) {
                (by.at).map_or(0, |at| filter::enchanted_as_x(s, s.battlefield()[at]))
            } else if matches!(players, vellum_card::Players::Chosen) {
                chosen_by(s, by).map_or(0, |player| u32::from(player.get()) + 1)
            } else {
                0
            };
            filter::attacks_one_of(s.object(s.battlefield()[i]), players, by.you, x)
        }
        // A permanent is face down until it is turned face up (see CR 708.2).
        Filter::FaceDown => s.object(s.battlefield()[i]).face().is_face_down(),
        Filter::WithCounter(Some(kind)) => {
            !vellum_kernel::Number::is_zero(s.counters_of(s.battlefield()[i], kind))
        }
        Filter::WithCounter(None) => s.counters(s.battlefield()[i]).any(),
        Filter::CountersAtLeast(kind, n) => s.counters_of(s.battlefield()[i], kind) >= n.into(),
        Filter::Token => s.object(s.battlefield()[i]).is_token_permanent(),
        // See CR 903.3d: "If an effect refers to controlling a commander, it refers to a
        // permanent on the battlefield that is a commander."
        Filter::Commander => s.is_commander(s.battlefield()[i]),
        // Names and mana costs are copiable values, settled before the layers this function serves.
        Filter::Named(name) => s.is_named(t, s.battlefield()[i], name),
        Filter::NameNotedInDraft(card) => (t.draft_notes(by.you, card).names.iter())
            .any(|name| s.is_named(t, s.battlefield()[i], name)),
        Filter::NameFirstPrintedIn(set) => {
            (set.names.iter()).any(|name| s.is_named(t, s.battlefield()[i], name))
        }
        Filter::Nameless => s.permanent_name(t, s.battlefield()[i]).is_empty(),
        Filter::Stat {
            stat,
            cmp,
            value: StatValue::Number(n),
        } => s.layer_stat_matches(t, i, stat, cmp, n),
        Filter::Stat {
            stat: Stat::Power,
            cmp: vellum_card::Comparison::Equal,
            value,
        } => super::host_quality::power_parity(d, value),
        Filter::Greatest(Stat::ManaValue, types) => has_greatest_mana_value(s, t, types, i),
        Filter::ManaCostIs(costs) => filter::mana_cost_is(s, t, s.battlefield()[i], costs),
        Filter::ManaCostHasX => filter::mana_cost_has_x(s, t, s.battlefield()[i]),
        Filter::ManaCostHasColor(colors) => super::symbols::has_symbol(s, t, i, colors, by),
        Filter::HasPhyrexianMana => filter::mana_cost_has_phyrexian(s, t, s.battlefield()[i]),
        Filter::HasForetell => s.has_foretell(t, s.battlefield()[i]),
        // Which card a permanent is, or is a copy of, is settled in layer 1.
        Filter::HasAdventure => s.has_adventure(t, s.battlefield()[i]),
        Filter::EnchantsCreature => s.enchants_creature(t, s.battlefield()[i]),
        Filter::DoubleFaced => s.is_double_faced(t, s.battlefield()[i]),
        Filter::Transformed => s.is_transformed(t, s.battlefield()[i]),
        Filter::InZone(zone) => zone == Zone::Battlefield,
        // The designation is the memo's player's while they control it (see CR 701.54e),
        // the controller layer 2 settled.
        Filter::RingBearer(players) => {
            filter::is_for(players, d.controller, by.you)
                && s.ring_bearer_memo(s.battlefield()[i]) == Some(d.controller)
        }
        // "With the chosen name": names are settled in layers 1 and 3, before these layers.
        Filter::Chosen(ChosenKind::CardName) => super::members::source_slot(s, by)
            .is_some_and(|slot| s.has_chosen_name(t, slot, s.battlefield()[i])),
        // "Each creature with mana value of the chosen quality": the mana value is of the mana
        // cost, a copiable value that no layer after the first changes.
        Filter::Chosen(ChosenKind::Parity) => super::members::source_slot(s, by)
            .and_then(|slot| s.chosen_of(slot, ChosenKind::Parity))
            .is_some_and(|value| value.is_parity_of(s.mana_value(t, s.battlefield()[i]))),
        // The value the ability's permanent or emblem chose (see CR 607.2d: "The second
        // ability refers only to a choice made as a result of the first ability."), compared
        // with the layer results so far. An effect of a resolved spell has no such object.
        Filter::Chosen(kind) => super::members::source_slot(s, by)
            .and_then(|slot| s.chosen_of(slot, kind))
            .is_some_and(|value| value.is_of(t, d.types, d.colors, d.subtypes)),
        Filter::Stickered(kind) => s.is_stickered(s.battlefield()[i], kind),
        Filter::HasDealtDamage => s.has_dealt_damage(s.battlefield()[i]),
        Filter::HasDealtCombatDamage => s.has_dealt_combat_damage(s.battlefield()[i]),
        // Counters, an Equipment, or an Aura its own controller controls (see CR 700.9).
        Filter::Modified => {
            s.counters(s.battlefield()[i]).any()
                || attached(s, t, i, Subtype::Equipment, None)
                || attached(s, t, i, Subtype::Aura, Some(d.controller))
        }
        Filter::Equipped => attached(s, t, i, Subtype::Equipment, None),
        Filter::ControllerControls(accepted) => {
            let controller = s.rows()[i].controller;
            (0..s.battlefield().len())
                .any(|j| s.rows()[j].controller == controller && passes(s, t, *accepted, j, by))
        }
        Filter::ControllerHasAtMost(most, counted) => {
            controller_has_at_most(s, t, (most, *counted), i, by)
        }
        Filter::EquippedWith(accepted) => {
            let host = s.battlefield()[i];
            let has = t.subtypes().has(Subtype::Equipment);
            (s.battlefield().iter().enumerate()).any(|(j, &other)| {
                s.object(other).attached_to() == Some(host)
                    && has.of(s.rows()[j].subtypes)
                    && passes(s, t, *accepted, j, by)
            })
        }
        Filter::Enchanted { ours } => {
            attached(s, t, i, Subtype::Aura, ours.then_some(d.controller))
        }
        Filter::EnchantedByYou => attached(s, t, i, Subtype::Aura, Some(by.you)),
        // The card table admits it only in an effect that begins in layer 7, once layer 6 has
        // given and taken every keyword (see CR 613.1f), or in one that begins in layer 6, which
        // waits for those of that layer that change the answer (see CR 613.8b).
        Filter::Keywords(keywords) => d.keywords.matches(keywords),
        // Admitted where a keyword is, for the same reasons.
        Filter::WithToxic => s.row_has_toxic(t, s.battlefield()[i], d),
        // Admitted only in an effect that begins in layer 7, before which the abilities were settled.
        Filter::HasManaAbility => s.has_mana_ability(t, s.battlefield()[i]),
        // Admitted only in an effect that begins in layer 7.
        Filter::NoAbilities => s.row_has_no_abilities(t, s.battlefield()[i], d),
        Filter::AttachedTo(_) if let Some(host) = static_ability::attached_to_a(filter) => {
            is_attached_to(s, t, host, i, by)
        }
        Filter::AttachedTo(objects) => shares_host(s, *objects, i, by),
        // Both permanents are on the battlefield, so no last known information is needed.
        Filter::InCombatWith(side, vellum_card::Objects::This) => by
            .at
            .is_some_and(|at| s.is_in_block_with(s.battlefield()[i], side, s.battlefield()[at])),
        Filter::InCombatWith(side, vellum_card::Objects::AttachedTo) => by
            .at
            .and_then(|at| s.object(s.battlefield()[at]).attached_to())
            .is_some_and(|host| s.is_in_block_with(s.battlefield()[i], side, host)),
        // Settled as the declaration of blockers ends (see CR 509.1h).
        Filter::Unblocked => s.is_unblocked(s.battlefield()[i]),
        Filter::Blocking => s.object(s.battlefield()[i]).is_blocking(),
        // "Yuna and enchantment creatures you control": the permanent with the ability.
        Filter::OneOf(vellum_card::Objects::This) => by.at == Some(i),
        // "Creatures you control other than enchanted creature": what it is attached to.
        Filter::OneOf(vellum_card::Objects::AttachedTo) => (by.at)
            .and_then(|at| s.object(s.battlefield()[at]).attached_to())
            .is_some_and(|host| host == s.battlefield()[i]),
        Filter::Not(filter) => !passes(s, t, *filter, i, by),
        Filter::All(filters) => filters.iter().all(|&filter| passes(s, t, filter, i, by)),
        Filter::AnyOf(filters) => filters.iter().any(|&filter| passes(s, t, filter, i, by)),
        Filter::Stat { .. }
        | Filter::ChosenNumberIs(_)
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
        | Filter::ProtectedBy(_)
        | Filter::HasCycling
        | Filter::HasUnearth
        | Filter::HasLevelUp
        | Filter::HasModular
        | Filter::HasFading
        | Filter::HasCumulativeUpkeep
        | Filter::HasSuspend
        | Filter::CommanderKeyword(_)
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayerOrPlaneswalkers(_)
        | Filter::AttackingAlone
        | Filter::AttackingAnotherPlayerThan(_)
        | Filter::HasWarp
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::Goaded
        | Filter::Renowned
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
        | Filter::SharesColorWithLastSpellCast
        | Filter::SharesColorWithActivationMana
        | Filter::SharesLandTypeWith(_)
        | Filter::Unpaired
        | Filter::Saddled
        | Filter::CrewedByThisThisTurn
        | Filter::BandedWithThis
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::CrewedThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::EnchantedByAnother
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasTapAbility
        | Filter::HasRampage
        | Filter::CouldProduceColorless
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
        | Filter::InCombatWith(..)
        | Filter::AttackingSameAs(_)
        | Filter::OneOf(_)
        | Filter::CreatedWithThis
        | Filter::Blocked
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::ExiledWithCardsNamed(_)
        | Filter::GraveArrival(_)
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::RepresentedByCard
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
        | Filter::AttachedToPlayer(_)
        | Filter::ActivatedThisTurn
        | Filter::CouldHaveAttackedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep => {
            unreachable!("the card table refuses a filter the layers cannot read")
        }
    }
}

/// Whether the permanent at battlefield position `i` is one of `types` that no other permanent of
/// those types has a greater mana value than ([`Filter::Greatest`]), by the card types the layers
/// have given so far. Mana value is of the mana cost, a copiable value that no layer after the
/// first changes, and an X in it is 0 on the battlefield (see CR 202.3e). Out of line:
/// only a game with such a card comes here.
#[cold]
#[inline(never)]
fn has_greatest_mana_value<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    types: Types,
    i: usize,
) -> bool {
    let rows = s.rows();
    let value = s.mana_value(t, s.battlefield()[i]);
    rows[i].types.intersects(types)
        && (s.battlefield().iter().zip(rows))
            .all(|(&other, row)| !row.types.intersects(types) || s.mana_value(t, other) <= value)
}

/// Whether the player who controls the permanent at battlefield position `i`, as the layers so far
/// left it, controls at most `most` permanents that pass `counted`
/// ([`Filter::ControllerHasAtMost`]). A position that stands for several identical tokens counts
/// each of them. Out of line: only a game with such a card comes here.
#[cold]
#[inline(never)]
fn controller_has_at_most<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    (most, counted): (u8, Filter),
    i: usize,
    by: Reader,
) -> bool {
    let controller = s.rows()[i].controller;
    let count = (s.battlefield().iter().enumerate())
        .filter(|&(j, _)| s.rows()[j].controller == controller && passes(s, t, counted, j, by))
        .fold(0_u64, |sum, (_, &slot)| {
            sum.saturating_add(s.multiplicity(slot))
        });
    count <= u64::from(most)
}

/// Whether the permanent at battlefield position `i` is attached to `objects`, as "Each Aura and
/// Equipment attached to it" asks: to the host of the permanent with the ability, or to that
/// permanent itself. An emblem's ability has neither.
fn shares_host<L: Layout>(
    s: &Rederive<'_, L>,
    objects: vellum_card::Objects,
    i: usize,
    by: Reader,
) -> bool {
    by.at.is_some_and(|at| {
        let source = s.battlefield()[at];
        let host = if matches!(objects, vellum_card::Objects::This) {
            Some(source)
        } else {
            s.object(source).attached_to()
        };
        host.is_some() && s.object(s.battlefield()[i]).attached_to() == host
    })
}

/// Whether the permanent at battlefield position `i` is attached to a permanent that passes `host`,
/// as "each Aura you control that's attached to a creature" asks. An Aura on a player has no such
/// host, and the Aura's controller need not be the host's (see CR 303.4e).
#[cold]
#[inline(never)]
fn is_attached_to<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    host: Filter,
    i: usize,
    by: Reader,
) -> bool {
    (s.object(s.battlefield()[i]).attached_to())
        .and_then(|slot| s.battlefield_position(slot))
        .is_some_and(|at| passes(s, t, host, at, by))
}

/// Whether a permanent with `subtype` in the layer results so far is attached to the permanent
/// at battlefield position `i`: an Equipment for "equipped", an Aura for "enchanted". With
/// `whose`, only one that player controls so far counts.
fn attached<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    i: usize,
    subtype: Subtype,
    whose: Option<Seat>,
) -> bool {
    let has = t.subtypes().has(subtype);
    let host = s.battlefield()[i];
    let rows = s.rows();
    s.battlefield().iter().enumerate().any(|(j, &other)| {
        s.object(other).attached_to() == Some(host)
            && has.of(rows[j].subtypes)
            && whose.is_none_or(|player| rows[j].controller == player)
    })
}

/// Whether any permanent passes `filter` against the layer results so far.
pub(super) fn any<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    filter: Filter,
    by: Reader,
) -> bool {
    // Resolve the subtype word and its mask once for a controller and subtype check.
    if let Filter::All(
        [Filter::SubtypeWord(word), Filter::Whose(players)]
        | [Filter::Whose(players), Filter::SubtypeWord(word)],
    ) = filter
    {
        let has = t.subtypes().has(word.read(&by.words));
        return has.possible()
            && s.rows().iter().any(|row| {
                filter::is_for(players, row.controller, by.you) && has.of(row.subtypes)
            });
    }
    (0..s.battlefield().len()).any(|i| passes(s, t, filter, i, by))
}

/// The characteristics `filter` reads of a permanent's layer results ([`passes`]): whether it
/// is tapped or attacking, is a token, its name and its mana value are the object's, which no layer after
/// the first changes.
#[allow(clippy::too_many_lines, reason = "one arm per filter")]
pub(crate) fn filter_reads(filter: Filter) -> Characteristics {
    match filter {
        Filter::Any
        | Filter::Owned(_)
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
        | Filter::NameFirstPrintedIn(_)
        | Filter::Named(_)
        | Filter::NameNotedInDraft(_)
        | Filter::ManaCostIs(_)
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::ManaCostHasX
        | Filter::ManaCostHasColor(_)
        | Filter::HasPhyrexianMana
        | Filter::Goaded
        | Filter::Renowned
        | Filter::Stickered(_)
        | Filter::Suspected
        | Filter::Prepared
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::GreatestOfController(..)
        | Filter::GreatestAmong(..)
        | Filter::LeastOfController(..)
        | Filter::Least(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::SharesColorWith(_)
        | Filter::SharesColorWithLastSpellCast
        | Filter::SharesColorWithActivationMana
        | Filter::SharesLandTypeWith(_)
        | Filter::Unpaired
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::Saddled
        | Filter::CrewedByThisThisTurn
        | Filter::BandedWithThis
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::CrewedThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::EnchantedByAnother
        | Filter::SharesCreatureTypeWithThis
        | Filter::Targets { .. }
        | Filter::SameNameAs(_)
        | Filter::SameNameAsSplicedOnto(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::CouldBeTargetedBy(_)
        | Filter::LastCardDrawnThisTurn
        | Filter::TargetedByAbilityOf(_)
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::AttackingSameAs(_)
        | Filter::OneOf(_)
        | Filter::CreatedWithThis
        | Filter::Chosen(
            ChosenKind::CardName
            | ChosenKind::Player
            | ChosenKind::Opponent
            | ChosenKind::TwoPlayers
            | ChosenKind::Word
            | ChosenKind::Direction
            | ChosenKind::Parity
            | ChosenKind::ColorOrColorless
            | ChosenKind::ArtifactOrColor
            | ChosenKind::TwoColors
            | ChosenKind::ColorAndCreatureType
            | ChosenKind::Anchor
            | ChosenKind::WordOfEach
            | ChosenKind::Keywords
            | ChosenKind::Number { .. },
        )
        | Filter::ChosenNumberIs(_)
        | Filter::HasFlashback
        | Filter::HasFreerunning
        | Filter::HasAdventure
        | Filter::EnchantsCreature
        | Filter::DoubleFaced
        | Filter::Modal
        | Filter::CastFrom(_)
        | Filter::InZone(_) => Characteristics::NONE,
        // Layer 6 gives and takes keywords and toxic, and takes disguise, disturb and unearth with
        // the other abilities.
        Filter::Keywords(_)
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
        | Filter::WithToxic => {
            Characteristics::ADDS_ABILITIES.union(Characteristics::REMOVES_ABILITIES)
        }
        // A basic land type gives a mana ability too (see CR 305.6).
        Filter::NoAbilities
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasTapAbility
        | Filter::HasRampage
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless => Characteristics::ADDS_ABILITIES
            .union(Characteristics::REMOVES_ABILITIES)
            .union(Characteristics::SUBTYPES),
        // Which permanents are compared; their mana values are the objects' own.
        Filter::Greatest(..) | Filter::Types(_) | Filter::Chosen(ChosenKind::CardType) => {
            Characteristics::TYPES
        }
        Filter::Supertypes(_) => Characteristics::SUPERTYPES,
        // See CR 700.6: any of the three makes it historic.
        Filter::Historic => Characteristics::TYPES
            .union(Characteristics::SUPERTYPES)
            .union(Characteristics::SUBTYPES),
        Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::SharesColorWithObjects(_)
        | Filter::SharesMostCommonColor
        | Filter::Colored
        | Filter::ColorNotedInDraft(_)
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::Chosen(ChosenKind::Color) => Characteristics::COLORS,
        // The subtypes of what is attached, and for an Aura whether its controller is the
        // permanent's or the reader.
        Filter::SubtypeWord(_)
        | Filter::CreatureTypeNotedInDraft(_)
        | Filter::CreatureTypeCountAtLeast(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesOneOf(..)
        | Filter::Chosen(
            ChosenKind::CreatureType
            | ChosenKind::PlaneswalkerType
            | ChosenKind::BasicLandType
            | ChosenKind::NonbasicLandType
            | ChosenKind::LandType
            | ChosenKind::SecondBasicLandType,
        )
        | Filter::Equipped
        | Filter::Enchanted { ours: false } => Characteristics::SUBTYPES,
        Filter::EquippedWith(accepted) => Characteristics::SUBTYPES.union(filter_reads(*accepted)),
        // Whose permanents are counted, and which of them.
        Filter::ControllerControls(counted) | Filter::ControllerHasAtMost(_, counted) => {
            Characteristics::CONTROLLER.union(filter_reads(*counted))
        }
        // What it is attached to is no result of a layer, but what that permanent is may be.
        Filter::AttachedTo(_) => {
            static_ability::attached_to_a(filter).map_or(Characteristics::NONE, filter_reads)
        }
        Filter::Modified | Filter::Enchanted { ours: true } | Filter::EnchantedByYou => {
            Characteristics::SUBTYPES.union(Characteristics::CONTROLLER)
        }
        // Its colors, and whose library "your library" is.
        Filter::SharesColorWithLibraryTop => {
            Characteristics::COLORS.union(Characteristics::CONTROLLER)
        }
        Filter::Whose(_) | Filter::OwnedByController | Filter::RingBearer(_) => {
            Characteristics::CONTROLLER
        }
        // The card table refuses it in a layer effect ([`passes`]), but these filters would read power or toughness.
        Filter::Stat { stat, value, .. } => {
            if stat == Stat::ManaValue
                && !matches!(
                    value,
                    StatValue::SourcePower
                        | StatValue::TriggeringPower
                        | StatValue::OwnPower
                        | StatValue::BasePower
                )
            {
                Characteristics::NONE
            } else {
                Characteristics::PT
            }
        }
        Filter::Not(filter) => filter_reads(*filter),
        Filter::All(filters) | Filter::AnyOf(filters) => filters
            .iter()
            .fold(Characteristics::NONE, |r, &f| r.union(filter_reads(f))),
    }
}
