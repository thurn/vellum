//! Evaluates filters against the results of the layers applied so far.
//!
//! Implements: none. Filter evaluation for the layer effects in the parent module.

use vellum_card::mana::devotion_symbols;
use vellum_card::{ChosenKind, Colors, Comparison, Stat, StatValue, Subtype, Types};
use vellum_kernel::derive::Rederive;
use vellum_kernel::query::{party_among, party_roles};
use vellum_kernel::static_ability;

use super::Reader;
use super::host_quality::shares_with_host;
use crate::filter::{self, Filter};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Characteristics, ObjectRef, Tracker, Zone};
use crate::table::GameTable;

/// The player the permanent with the ability chose, if it has chosen one.
fn chosen_by<L: Layout>(s: &Rederive<'_, L>, by: Reader) -> Option<crate::ids::Seat> {
    by.at.and_then(|at| s.chosen_player(s.battlefield()[at]))
}

/// Whether the permanent at battlefield position `i` passes `filter` using the layer results so
/// far. Layers do not change tapped status or mana value, so those are read from the object.
#[allow(
    clippy::too_many_lines,
    reason = "every filter is read or refused explicitly"
)]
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
        // Only a spell's cost reads the colors. A permanent can't flash back and is no modal spell.
        Filter::SharesColorWithThis
        | Filter::HasFlashback
        | Filter::HasFreerunning
        | Filter::Modal
        // Nor is it the nth spell that anyone cast.
        | Filter::SpellCastOrdinalThisTurn(_) => false,
        // Every change of the top card makes the layers' results stale.
        Filter::SharesColorWithLibraryTop => s.shares_color_with_library_top(t, d.colors, by.you),
        Filter::Colored => !d.colors.is_empty(),
        Filter::SharesColorWithObjects(vellum_card::Objects::AttachedTo)
        | Filter::SharesCreatureTypeWithObjects(vellum_card::Objects::AttachedTo) => {
            shares_with_host(s, t, filter, d, by)
        }
        Filter::Multicolored => d.colors.is_multicolored(),
        Filter::ColorCount(n) => d.colors.0.count_ones() == u32::from(n),
        // Noted as the permanent entered, and forgotten as the next turn begins.
        Filter::EnteredThisTurn => s.tracked(Tracker::EnteredThisTurn, s.battlefield()[i]),
        Filter::Whose(vellum_card::Players::Chosen) => chosen_by(s, by) == Some(d.controller),
        Filter::Owned(vellum_card::Players::Chosen) => {
            let owner = s.object(s.battlefield()[i]).owner();
            owner.is_some() && chosen_by(s, by) == owner
        }
        // "Creatures enchanted player controls" (see CR 303.4b), read as attacking them is below.
        Filter::Whose(vellum_card::Players::Enchanted) => (by.at).is_some_and(|at| {
            s.object(s.battlefield()[at]).enchanted_player() == Some(d.controller)
        }),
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
            let x = if matches!(players, vellum_card::Players::Enchanted) {
                (by.at).map_or(0, |at| filter::enchanted_as_x(s, s.battlefield()[at]))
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
        // A name is a copiable value, settled before the layers this function serves.
        Filter::Named(name) => s.permanent_name(t, s.battlefield()[i]) == name,
        Filter::Nameless => s.permanent_name(t, s.battlefield()[i]).is_empty(),
        Filter::Stat {
            stat: Stat::ManaValue,
            cmp: Comparison::AtMost,
            value: StatValue::Number(n),
        } => u64::try_from(n).is_ok_and(|n| s.mana_value(t, s.battlefield()[i]) <= n),
        Filter::Greatest(Stat::ManaValue, types) => has_greatest_mana_value(s, t, types, i),
        // A mana cost is a copiable value too.
        Filter::ManaCostIs(costs) => filter::mana_cost_is(s, t, s.battlefield()[i], costs),
        Filter::ManaCostHasX => filter::mana_cost_has_x(s, t, s.battlefield()[i]),
        Filter::HasPhyrexianMana => filter::mana_cost_has_phyrexian(s, t, s.battlefield()[i]),
        Filter::HasForetell => s.has_foretell(t, s.battlefield()[i]),
        // Which card a permanent is, or is a copy of, is settled in layer 1.
        Filter::HasAdventure => s.has_adventure(t, s.battlefield()[i]),
        Filter::EnchantsCreature => s.enchants_creature(t, s.battlefield()[i]),
        Filter::DoubleFaced => s.is_double_faced(t, s.battlefield()[i]),
        // Transforming a permanent makes the layers' results stale.
        Filter::Transformed => s.is_transformed(t, s.battlefield()[i]),
        // The layers apply to permanents, which are on the battlefield.
        Filter::InZone(zone) => zone == Zone::Battlefield,
        // The designation is the memo's player's while they control it (see CR 701.54e),
        // the controller layer 2 settled.
        Filter::RingBearer(players) => {
            filter::is_for(players, d.controller, by.you)
                && s.ring_bearer_memo(s.battlefield()[i]) == Some(d.controller)
        }
        // "Lands your opponents control with the chosen name": the name is settled in layers 1 and
        // 3, before the layers this function serves.
        Filter::Chosen(ChosenKind::CardName) => by
            .at
            .and_then(|at| s.chosen_of(s.battlefield()[at], ChosenKind::CardName)?.card_name(t))
            .is_some_and(|name| s.has_name(t, s.battlefield()[i], name)),
        // "Each creature with mana value of the chosen quality": the mana value is of the mana
        // cost, a copiable value that no layer after the first changes.
        Filter::Chosen(ChosenKind::Parity) => by
            .at
            .and_then(|at| s.chosen_of(s.battlefield()[at], ChosenKind::Parity))
            .is_some_and(|value| value.is_parity_of(s.mana_value(t, s.battlefield()[i]))),
        // The value the ability's permanent chose as it entered (see CR 607.2d: "The second
        // ability refers only to a choice made as a result of the first ability."), compared
        // with the layer results so far. An effect of a resolved spell has no such permanent.
        Filter::Chosen(kind) => by
            .at
            .and_then(|at| s.chosen_of(s.battlefield()[at], kind))
            .is_some_and(|value| value.is_of(t, d.types, d.colors, d.subtypes)),
        // See CR 120.1: "Objects can deal damage to battles, creatures, planeswalkers, and
        // players."
        Filter::HasDealtDamage => {
            (s.marks(s.battlefield()[i])).contains(vellum_kernel::memos::ObjectMarks::DEALT_DAMAGE)
        }
        // See CR 700.9: "A permanent is modified if it has one or more counters on it (see rule
        // 122), if it is equipped (see rule 301.5), or if it is enchanted by an Aura that is
        // controlled by that permanent's controller (see rule 303.4)."
        Filter::Modified => {
            s.counters(s.battlefield()[i]).any()
                || attached(s, t, i, Subtype::Equipment, None)
                || attached(s, t, i, Subtype::Aura, Some(d.controller))
        }
        Filter::Equipped => attached(s, t, i, Subtype::Equipment, None),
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
        // Admitted only in an effect that begins in layer 7.
        Filter::NoAbilities => s.row_has_no_abilities(t, s.battlefield()[i], d),
        Filter::AttachedTo(_) if let Some(host) = static_ability::attached_to_a(filter) => {
            is_attached_to(s, t, host, i, by)
        }
        Filter::AttachedTo(objects) => shares_host(s, *objects, i, by),
        // The permanent with the ability (or what it is attached to) and the one asked about
        // are both on the battlefield, so no last known information is needed.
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
        Filter::Not(filter) => !passes(s, t, *filter, i, by),
        Filter::All(filters) => filters.iter().all(|&filter| passes(s, t, filter, i, by)),
        Filter::AnyOf(filters) => filters.iter().any(|&filter| passes(s, t, filter, i, by)),
        Filter::Stat { .. }
        | Filter::ChosenNumberIs(_)
        | Filter::CastFromOwnersHand
        | Filter::HasDisguise
        | Filter::HasMorph
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::ProtectedBy(_)
        | Filter::HasCycling
        | Filter::HasUnearth
        | Filter::HasLevelUp
        | Filter::HasModular
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::HasWarp
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::Goaded
        | Filter::Renowned
        | Filter::Suspected
        | Filter::Greatest(..)
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::GreatestOfController(..)
        | Filter::LeastOfController(..)
        | Filter::Least(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::SharesColorWith(_)
        | Filter::SharesLandTypeWith(_)
        | Filter::Unpaired
        | Filter::Saddled
        | Filter::CrewedByThisThisTurn
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::EnchantedByAnother
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasTapAbility
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::Targets { .. }
        | Filter::SameNameAs(_)
        | Filter::SameNameAsSplicedOnto(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesColorWithObjects(_)
        | Filter::SharesOneOf(..)
        | Filter::CouldBeTargetedBy(_)
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        | Filter::InCombatWith(..)
        | Filter::OneOf(_)
        | Filter::Blocked
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::RepresentedByCard
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredSinceYourLastTurnEnded
        | Filter::EnteredUnderYouThisTurn
        | Filter::PutCounterOnThisTurn
        | Filter::AttackedThisCombat
        | Filter::AttachedToPlayer(_)
        | Filter::ActivatedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep => {
            unreachable!("the card table refuses a filter the layers cannot read")
        }
    }
}

/// Whether the permanent at battlefield position `i` is one of `types` that no other permanent of
/// those types has a greater mana value than ([`Filter::Greatest`]), by the card types the layers
/// have given so far. Mana value is of the mana cost, a copiable value that no layer after the
/// first changes, and an X in it is 0 on the battlefield (see [CR 202.3e]). Out of line:
/// only a game with such a card comes here.
///
/// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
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
        | Filter::AttackingPlayer(_)
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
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
        | Filter::AttackedThisCombat
        | Filter::ActivatedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep
        | Filter::WithCounter(_)
        | Filter::CountersAtLeast(..)
        | Filter::Token
        | Filter::Commander
        | Filter::Named(_)
        | Filter::ManaCostIs(_)
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::ManaCostHasX
        | Filter::HasPhyrexianMana
        | Filter::Goaded
        | Filter::Renowned
        | Filter::Suspected
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::GreatestOfController(..)
        | Filter::LeastOfController(..)
        | Filter::Least(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::SharesColorWith(_)
        | Filter::SharesLandTypeWith(_)
        | Filter::Unpaired
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::Saddled
        | Filter::CrewedByThisThisTurn
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::EnchantedByAnother
        | Filter::SharesCreatureTypeWithThis
        | Filter::Targets { .. }
        | Filter::SameNameAs(_)
        | Filter::SameNameAsSplicedOnto(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::CouldBeTargetedBy(_)
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::OneOf(_)
        | Filter::Chosen(
            ChosenKind::CardName
            | ChosenKind::Player
            | ChosenKind::Opponent
            | ChosenKind::Word
            | ChosenKind::Parity
            | ChosenKind::ColorOrColorless
            | ChosenKind::ArtifactOrColor
            | ChosenKind::TwoColors
            | ChosenKind::ColorAndCreatureType
            | ChosenKind::Anchor
            | ChosenKind::Number { .. },
        )
        | Filter::ChosenNumberIs(_)
        | Filter::HasFlashback
        | Filter::HasFreerunning
        | Filter::HasAdventure
        | Filter::EnchantsCreature
        | Filter::DoubleFaced
        | Filter::Modal
        | Filter::CastFromOwnersHand
        | Filter::InZone(_) => Characteristics::NONE,
        // Layer 6 gives and takes keywords and toxic, and takes disguise, disturb and unearth with
        // the other abilities.
        Filter::Keywords(_)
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
        | Filter::WithToxic => {
            Characteristics::ADDS_ABILITIES.union(Characteristics::REMOVES_ABILITIES)
        }
        // A basic land type gives a mana ability too (see CR 305.6).
        Filter::NoAbilities
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasTapAbility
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
        | Filter::Colored
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::Chosen(ChosenKind::Color) => Characteristics::COLORS,
        // The subtypes of what is attached, and for an Aura whether its controller is the
        // permanent's or the reader.
        Filter::SubtypeWord(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesOneOf(..)
        | Filter::Chosen(
            ChosenKind::CreatureType | ChosenKind::PlaneswalkerType | ChosenKind::BasicLandType,
        )
        | Filter::Equipped
        | Filter::Enchanted { ours: false } => Characteristics::SUBTYPES,
        Filter::EquippedWith(accepted) => Characteristics::SUBTYPES.union(filter_reads(*accepted)),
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
                    StatValue::SourcePower | StatValue::OwnPower | StatValue::BasePower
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

/// The devotion to `colors` of `you`, the controller after layer 2 of the permanent whose
/// ability reads it (see CR 700.5): the symbols of those colors in the mana costs of the
/// permanents `you` control as the layers so far left them, each cost after copy effects,
/// which apply before every layer (see CR 700.5a). A stack of tokens counts each token.
pub(super) fn devotion<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    colors: Colors,
    you: Seat,
) -> usize {
    let extra_kind = t.rules_of(vellum_kernel::rule_changes::RuleKind::ExtraDevotion);
    let mut total = s
        .battlefield()
        .iter()
        .zip(s.rows())
        .filter(|(_, row)| row.controller == you)
        .map(|(&slot, _)| {
            let symbols = devotion_symbols(s.copiable(slot).mana_cost(t), colors);
            let each = usize::try_from(symbols).unwrap_or(usize::MAX);
            each.saturating_mul(usize::try_from(s.multiplicity(slot)).unwrap_or(usize::MAX))
        })
        .fold(0, usize::saturating_add);
    if !extra_kind.is_empty() {
        for (&slot, row) in s.battlefield().iter().zip(s.rows()) {
            total = total.saturating_add(s.extra_devotion_from(
                t,
                slot,
                extra_kind,
                row.controller,
                you,
            ));
        }
    }
    total
}

/// The number of creatures in the party of `you`, the controller after layer 2 of the permanent
/// whose ability reads it (see CR 700.8), by the types and controllers the layers so far left
/// each permanent.
pub(super) fn party<L: Layout>(s: &Rederive<'_, L>, t: &GameTable, you: Seat) -> usize {
    let mut creatures = (s.battlefield().iter().zip(s.rows()))
        .filter(|(_, row)| row.controller == you && row.types.contains(Types::CREATURE))
        .map(|(&slot, row)| {
            let has = |subtype| row.subtypes.contains(t.subtypes(), subtype);
            (party_roles(&has), s.multiplicity(slot))
        });
    usize::from(party_among(&mut creatures))
}

/// The number of permanents that pass `filter`, each token of a stack counted. With `other`,
/// the permanent with the ability is left out, or one token of its stack.
pub(super) fn count_permanents<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    filter: Filter,
    other: bool,
    by: Reader,
) -> usize {
    let battlefield = s.battlefield();
    let passing = (0..battlefield.len()).filter(|&i| passes(s, t, filter, i, by));
    let count = if s.has_stacks() {
        passing.fold(0usize, |count, i| {
            let each = usize::try_from(s.multiplicity(battlefield[i])).unwrap_or(usize::MAX);
            count.saturating_add(each)
        })
    } else {
        passing.count()
    };
    let left_out = other && by.at.is_some_and(|at| passes(s, t, filter, at, by));
    count - usize::from(left_out)
}

/// "Other [permanents] with the same name as that [permanent]": the permanents that every other of
/// `parts` accepts and that have a name in common with `that`, without `that` itself, each token of a
/// stack counted. An object with no name shares none (see CR 201.2a).
#[cold]
#[inline(never)]
pub(super) fn count_namesakes<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    parts: &[Filter],
    that: L::Slot,
    by: Reader,
) -> usize {
    let names = s.names_of(t, that);
    let same_name =
        |i: usize| vellum_kernel::filter::same_name(names, s.names_of(t, s.battlefield()[i]));
    let compared = (
        static_ability::SHARES_ITS_NAME,
        &same_name as &dyn Fn(usize) -> bool,
    );
    count_alike(s, t, (parts, Some(that)), compared, by)
}

/// "Other [permanents] that share a creature type with [that permanent]": the permanents that every
/// other of `parts` accepts and that have a creature type in common with `that` as layer 4 left
/// both, without `that` itself, each token of a stack counted once however many types it shares. A
/// permanent with no creature type shares none (see CR 205.3m).
#[cold]
#[inline(never)]
pub(super) fn count_kin<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    parts: &[Filter],
    that: L::Slot,
    by: Reader,
) -> usize {
    let at =
        (s.battlefield_position(that)).expect("a layer changes a permanent on the battlefield");
    let types = s.rows()[at].subtypes;
    let shares = |i: usize| {
        vellum_kernel::filter::subtypes_share_creature_type(t, types, s.rows()[i].subtypes)
    };
    let compared = (
        static_ability::SHARES_ITS_CREATURE_TYPE,
        &shares as &dyn Fn(usize) -> bool,
    );
    count_alike(s, t, (parts, Some(that)), compared, by)
}

/// "[Permanents] with the same name as the exiled card": the permanents that every other of `parts`
/// accepts and that have a name in common with a card exiled with `source`, each token of a stack
/// counted once however many cards it shares a name with. None while no card is exiled with it.
#[cold]
#[inline(never)]
pub(super) fn count_named_as_exiled<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    parts: &[Filter],
    source: ObjectRef<L>,
    by: Reader,
) -> usize {
    let cards = (s.exiled_with(t, source)).filter(|card| !s.object(card).is_token());
    let same_name = |i: usize| {
        let names = s.names_of(t, s.battlefield()[i]);
        cards.any(|card| vellum_kernel::filter::same_name(names, s.names_of(t, card)))
    };
    let compared = (
        static_ability::SHARES_EXILED_NAME,
        &same_name as &dyn Fn(usize) -> bool,
    );
    count_alike(s, t, (parts, None), compared, by)
}

/// The permanents other than `that`, if it names one, which `alike` accepts, by their place on the battlefield, and
/// so does each of `parts` but `compared`, the part that `alike` reads. Each token of a stack
/// counts, and `that` leaves out one token of its own.
#[cold]
#[inline(never)]
fn count_alike<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    (parts, that): (&[Filter], Option<L::Slot>),
    (compared, alike): (Filter, &dyn Fn(usize) -> bool),
    by: Reader,
) -> usize {
    (0..s.battlefield().len())
        .filter(|&i| alike(i))
        .filter(|&i| {
            (parts.iter())
                .filter(|&&part| part != compared)
                .all(|&part| passes(s, t, part, i, by))
        })
        .map(|i| {
            let slot = s.battlefield()[i];
            let each = usize::try_from(s.multiplicity(slot)).unwrap_or(usize::MAX);
            each - usize::from(Some(slot) == that)
        })
        .fold(0, usize::saturating_add)
}

/// "Other [permanents]" than `that`, one a static ability affects: those that pass `filter`, without
/// `that` itself if it does, each token of a stack counted.
#[cold]
#[inline(never)]
pub(super) fn count_others<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    filter: Filter,
    that: L::Slot,
    by: Reader,
) -> usize {
    let itself = (s.battlefield_position(that)).is_some_and(|at| passes(s, t, filter, at, by));
    count_permanents(s, t, filter, false, by) - usize::from(itself)
}

/// "The number of [kind] counters on [permanents]": those on each permanent that `filter` accepts,
/// each token of a stack counted.
pub(super) fn count_counters<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    filter: Filter,
    kind: vellum_card::CounterKind,
    by: Reader,
) -> usize {
    (0..s.battlefield().len())
        .filter(|&i| passes(s, t, filter, i, by))
        .map(|i| s.counters_on_each(s.battlefield()[i], kind))
        .fold(0, usize::saturating_add)
}

/// "The number of [kind] counters on other [permanents]": those on each permanent that the filter
/// accepts except `that`, or except one token of its stack.
#[cold]
#[inline(never)]
pub(super) fn count_others_counters<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    (filter, kind): (Filter, vellum_card::CounterKind),
    that: L::Slot,
    by: Reader,
) -> usize {
    (0..s.battlefield().len())
        .filter(|&i| passes(s, t, filter, i, by))
        .map(|i| {
            let slot = s.battlefield()[i];
            let counters = s.counters_on_each(slot, kind);
            if slot != that {
                return counters;
            }
            let stacked = usize::try_from(s.multiplicity(slot)).unwrap_or(usize::MAX);
            counters - counters / stacked.max(1)
        })
        .fold(0, usize::saturating_add)
}

/// "[Permanents] attached to it": the permanents attached to `host` that every other of `parts`
/// accepts, each token of a stack counted.
#[cold]
#[inline(never)]
pub(super) fn count_attached<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    parts: &[Filter],
    host: L::Slot,
    by: Reader,
) -> usize {
    (0..s.battlefield().len())
        .filter(|&i| s.object(s.battlefield()[i]).attached_to() == Some(host))
        .filter(|&i| {
            (parts.iter())
                .filter(|&&part| part != static_ability::ATTACHED_TO_IT)
                .all(|&part| passes(s, t, part, i, by))
        })
        .map(|i| usize::try_from(s.multiplicity(s.battlefield()[i])).unwrap_or(usize::MAX))
        .fold(0, usize::saturating_add)
}

/// "The greatest mana value among [permanents]" that pass `filter`, and 0 with none, as a
/// power that a characteristic-defining ability sets (see [CR 613.4a]): "Layer 7a: Effects from
/// characteristic-defining abilities that define power and/or toughness are applied." No layer
/// changes a mana value, and a token copy has that of what it copies (see CR 202.3). With
/// `other`, the permanent with the ability is left out, but not the other tokens of its stack.
///
/// [CR 613.4a]: https://yawgatog.com/resources/magic-rules/#R6134a
#[cold]
#[inline(never)]
pub(super) fn greatest_mana_value<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    filter: Filter,
    other: bool,
    by: Reader,
) -> Result<usize, Full> {
    let left_out = |i: usize| other && by.at == Some(i) && s.multiplicity(s.battlefield()[i]) == 1;
    let greatest = (0..s.battlefield().len())
        .filter(|&i| !left_out(i))
        .filter(|&i| passes(s, t, filter, i, by))
        .map(|i| s.mana_value(t, s.battlefield()[i]))
        .max();
    usize::try_from(greatest.unwrap_or(0)).map_err(|_| Full::here())
}
