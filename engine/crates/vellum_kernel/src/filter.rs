//! Evaluating a [`Filter`], the predicates targets and affected sets are written in
//! (architecture §6.2), against a game state.
//!
//! Implements: none. Reads the vocabulary's predicates; the submodules implement their rules.

mod activated;
mod adventure;
mod aimed;
mod amounts;
mod attached;
mod bushido;
mod combined;
mod cycling;
mod double_faced;
mod foretell;
mod graveyard_copy;
mod keyword_cost;
mod kicked;
mod madness;
mod mana_cost;
mod names;
mod no_abilities;
mod own_abilities;
mod parity;
mod players;
mod rebound;
mod shared;
mod split_second;
mod suspend;
mod toxic;
mod warp;
pub use parity::parity_holds;

pub use vellum_card::Filter;
use vellum_card::{
    CardDef, ChosenKind, Colors, Comparison, CostKeyword, Face, FaceIx, Keywords, Objects, Players,
    Stat, StatValue, Types, Words, Zone,
};

pub use self::activated::is_mana as is_mana_ability;
pub use self::activated::prints_one as prints_activated_ability;
pub use self::activated::prints_one_beyond_mana as prints_non_mana_activated_ability;
pub use self::activated::prints_one_with_tap as prints_tap_ability;
pub use self::activated::{prints_colorless_mana, prints_mana as prints_mana_ability};
pub use self::aimed::ability_targets;
pub(crate) use self::amounts::reads_mana_value_of;
pub use self::combined::{
    attacks_one_of, creature_types, subtypes_share_creature_type, targets_match,
};
use self::combined::{combined, on_either};
pub(crate) use self::combined::{passes_so_far, printed_flashback};
pub(crate) use self::cycling::has_own_cycling;
pub use self::cycling::prints_cycling;
pub use self::foretell::{foretold_you_own, prints_foretell};
pub use self::kicked::prints_kicker;
use self::mana_cost::either_cost_has_color;
pub use self::mana_cost::{
    face_cost_has_color, mana_cost_has_color, mana_cost_has_phyrexian, mana_cost_has_x,
    mana_cost_is,
};
pub use self::names::{Names, same_name};
pub use self::no_abilities::prints_casting_ability;
pub use self::no_abilities::prints_none as prints_no_abilities;
pub use self::own_abilities::{prints_level_up, prints_modular};
pub use self::players::{enchanted_as_x, is_an_opponent, is_for, names_as_x, reads};
use self::players::{is_for_x, owned, owned_by_all, owned_by_controller};
pub use self::shared::shares_one_of;
pub use self::toxic::prints_toxic;
use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::state::{Derived, Flag, State};
use crate::table::{Capability, GameTable};

/// What a [`Filter`] accepts in a game. Evaluating one is a pass over a candidate set; the
/// hot ones become ANDs over per-slot attribute bitboards as the cards that need them arrive.
///
/// The filter is vocabulary (`vellum_card`), which knows nothing of the state, so its meaning
/// is this trait: bring it into scope to evaluate one.
///
/// A filter is read for the spell or ability it is part of: `you` is its controller, and
/// `words` are the text changes of the object it is printed on ([`State::words_of`]), through
/// which the color words and subtypes it names are read ([`vellum_card::words`]).
pub trait Evaluate {
    /// Whether the object in `slot` passes, evaluated for player `you` through `words`,
    /// where X is 0.
    fn matches<L: Layout>(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
        you: Seat,
        words: &Words,
    ) -> bool {
        self.matches_x(s, t, slot, you, words, 0)
    }

    /// Whether the object in `slot` passes, evaluated for player `you` through `words` and
    /// the value `x` of X.
    fn matches_x<L: Layout>(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
        you: Seat,
        words: &Words,
        x: u32,
    ) -> bool;

    /// Like [`Self::matches_x`], preserving the full X of a spell in the large layout.
    fn matches_wide<L: Layout>(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
        you: Seat,
        words: &Words,
        x: u64,
    ) -> bool;

    /// The members of `within` that pass, where X is 0.
    fn select<L: Layout>(
        &self,
        s: &State<L>,
        t: &GameTable,
        within: Bitboard<L::Slot>,
        you: Seat,
        words: &Words,
    ) -> Bitboard<L::Slot> {
        self.select_x(s, t, within, you, words, 0)
    }

    /// The members of `within` that pass, for the value `x` of X.
    fn select_x<L: Layout>(
        &self,
        s: &State<L>,
        t: &GameTable,
        within: Bitboard<L::Slot>,
        you: Seat,
        words: &Words,
        x: u32,
    ) -> Bitboard<L::Slot> {
        within.filter(|slot| self.matches_x(s, t, slot, you, words, x))
    }
}

/// The layers' results for the object in `slot`, if it is a permanent. Always inline: nearly
/// every filter test asks it, and the compiler leaves it out of line as the filters grow, which
/// cost the champion benchmark 1% of its instructions.
#[allow(clippy::inline_always)]
#[inline(always)]
fn derived_of<L: Layout>(s: &State<L>, slot: L::Slot) -> Option<&Derived<L>> {
    s.object(slot).on_battlefield().then(|| s.derived(slot))
}

/// Outside the battlefield, read the face directly unless another zone can have layer effects.
/// Test this only in the filters that need characteristics, after checking for a permanent.
#[inline]
fn needs_layers<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    s.reaches_elsewhere() || t.can(Capability::OtherZoneCharacteristics)
}

impl Evaluate for Filter {
    #[inline]
    fn matches_x<L: Layout>(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
        you: Seat,
        words: &Words,
        x: u32,
    ) -> bool {
        self.matches_wide(s, t, slot, you, words, u64::from(x))
    }

    #[allow(clippy::too_many_lines, reason = "one arm per filter")]
    fn matches_wide<L: Layout>(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
        you: Seat,
        words: &Words,
        wide: u64,
    ) -> bool {
        // Keep the full X through nested filters. Only the tests that read an index need a u32.
        let x = u32::try_from(wide).unwrap_or(u32::MAX);
        let o = s.object(slot);
        match *self {
            Filter::Any => true,
            Filter::Types(types) => match derived_of(s, slot) {
                Some(d) => d.types,
                None if needs_layers(s, t) => s.elsewhere(t, slot).types,
                None => s.definition(slot).face(t).types,
            }
            .intersects(types),
            Filter::Supertypes(supertypes) => match derived_of(s, slot) {
                Some(d) => d.supertypes,
                None if needs_layers(s, t) => s.elsewhere(t, slot).supertypes,
                None => s.definition(slot).face(t).supertypes,
            }
            .intersects(supertypes),
            Filter::SubtypeWord(word) => {
                let subtype = word.read(words);
                match derived_of(s, slot) {
                    Some(d) => d.subtypes.contains(t.subtypes(), subtype),
                    None if needs_layers(s, t) => s
                        .elsewhere(t, slot)
                        .subtypes
                        .contains(t.subtypes(), subtype),
                    // Read the candidate's type line through its own words.
                    None => {
                        let printed = s.definition(slot).face(t).subtypes;
                        printed.read(&s.words_of(slot)).contains(subtype)
                    }
                }
            }
            Filter::Keywords(keywords) => s.keywords(t, slot).matches(keywords),
            Filter::ColorWords(colors) => match derived_of(s, slot) {
                Some(d) => d.colors,
                None if needs_layers(s, t) => s.elsewhere(t, slot).colors,
                None => s.definition(slot).face(t).colors,
            }
            .intersects(colors.read(words)),
            // The object's colors after characteristic-defining abilities (see CR 105.2c), so a
            // card with devoid is colorless wherever it is.
            Filter::Colorless => s.colors(t, slot).is_empty(),
            Filter::Colored => !s.colors(t, slot).is_empty(),
            // See CR 105.2b: "A multicolored object is two or more of the five colors."
            Filter::Multicolored => s.colors(t, slot).is_multicolored(),
            // See CR 105.2a, see CR 105.2b: exact count of colors.
            Filter::ColorCount(n) => s.colors(t, slot).0.count_ones() == u32::from(n),
            // See CR 108.4a: a card that is no permanent or spell has no controller, and "its
            // owner" is used instead, which is what the query answers ([`State::controller`]).
            // A card in a shared library or graveyard has no owner and is each player's, as
            // for `Owned`. A permanent is in neither, so it is not asked.
            Filter::Whose(players) => match derived_of(s, slot) {
                Some(d) => is_for_x(players, d.controller, you, x),
                None => {
                    is_for_x(players, o.base_controller, you, x)
                        || (s.zones.mask == 0 && owned_by_all(s, slot, players, you, x))
                }
            },
            // A card in a shared library or graveyard is each player's (the shared-deck
            // format: "Anything referring to 'your' graveyard or library is referencing the
            // shared zone").
            Filter::Owned(players) => owned(s, slot, players, you, x),
            Filter::OwnedByController => owned_by_controller(s, slot),
            Filter::Tapped => o.flags.has(Flag::Tapped),
            // See CR 508.1k: "Each chosen creature still controlled by the active player
            // becomes an attacking creature." See CR 508.4: so is one put onto the
            // battlefield attacking.
            // See CR 506.4: a creature removed from combat "stops being an attacking,
            // blocking, blocked, and/or unblocked creature."
            Filter::Attacking => o.is_attacking(),
            Filter::Unblocked => s.is_unblocked(slot),
            // See CR 509.1g: a creature declared as a blocker "remains a blocking creature
            // until it's removed from combat or the combat phase ends".
            Filter::Blocking => o.is_blocking(),
            // See CR 509.1h: "A creature remains blocked even if all the creatures blocking it
            // are removed from combat."
            Filter::Blocked => o.is_blocked(),
            Filter::DealtDamageThisTurn => s.was_damaged(slot),
            Filter::DealtNoncombatDamageThisTurn => s.was_dealt_noncombat_damage(slot),
            // See CR 707.10: "a copy of a spell isn't cast". A copy that was cast remembers it.
            Filter::WasCast => o.zone() == Zone::Stack && (!o.is_token() || s.was_cast(slot)),
            Filter::AttackedThisTurn => s.tracked(crate::trackers::Tracker::AttackedThisTurn, slot),
            Filter::AttackedOrBlockedSinceYourLastUpkeep => {
                s.attacked_or_blocked_since_upkeep(slot, you)
            }
            Filter::AttackedThisCombat => s.attacked_this_combat(slot),
            Filter::EnteredThisTurn => s.tracked(crate::trackers::Tracker::EnteredThisTurn, slot),
            Filter::WithCounter(Some(kind)) => !s.counters_of(slot, kind).is_zero(),
            Filter::WithCounter(None) => s.counters(slot).any(),
            Filter::Token => o.is_token_permanent(),
            // See CR 903.3d: "If an effect refers to a commander in a specific zone, it refers
            // to a card in that zone that is a commander." The candidates are the zone's already.
            Filter::Commander => s.is_commander(slot),
            // A face-down permanent's name is the empty string, which no card names.
            Filter::Named(name) => s.permanent_name(t, slot) == name,
            // Its copiable mana cost, which a face with no mana cost lacks (see CR 202.1b).
            Filter::ManaCostIs(costs) => mana_cost_is(s, t, slot, costs),
            Filter::ManaCostHasX => mana_cost_has_x(s, t, slot),
            Filter::HasPhyrexianMana => mana_cost_has_phyrexian(s, t, slot),
            Filter::ManaCostHasColor(colors) => mana_cost_has_color(s, t, slot, colors.read(words)),
            // A target's "with the same name as that spell": X is the spell the ability
            // triggered on.
            Filter::SameNameAs(vellum_card::Objects::TriggeredOn) => {
                names::shares_with_spell(s, t, slot, x)
            }
            // "Aura that's attached to a permanent": no other object needs naming. An Aura
            // that enchants a player is attached to no object (see CR 303.4b).
            Filter::AttachedTo(&vellum_card::Objects::All {
                zone: vellum_card::Zone::Battlefield,
                filter: Filter::Any,
            }) => o.attached_to().is_some(),
            // Only a resolution names the other objects or chooses a name, and its interpreter
            // reads them itself (`vellum_rules`' `Scene::passing`): here there is no object
            // or name to compare with.
            Filter::SameNameAs(_)
            | Filter::SameNameAsSplicedOnto(_)
            | Filter::OneOf(_)
            | Filter::AttachedTo(_)
            | Filter::AttachedToPlayer(_)
            | Filter::Chosen(ChosenKind::CardName) => false,
            Filter::InZone(zone) => o.zone == zone,
            Filter::Not(f) => !f.matches_wide(s, t, slot, you, words, wide),
            Filter::All(fs) => combined::group::<L, true>(fs, s, t, slot, you, words, wide),
            Filter::AnyOf(fs) => combined::group::<L, false>(fs, s, t, slot, you, words, wide),
            Filter::Stat { .. }
            | Filter::Greatest(..)
            | Filter::SameNameAsSpellCastThisTurn
            | Filter::GreatestOfController(..)
            | Filter::LeastOfController(..)
            | Filter::Least(..)
            | Filter::AttackingYouOrYourPlaneswalkers
            | Filter::AttackingAlone
            | Filter::AttackingPlayer(_)
            | Filter::ProtectedBy(_)
            | Filter::SharesNameWithAnother(_)
            | Filter::SharesCreatureTypeWith(_)
            | Filter::SharesColorWith(_)
            | Filter::SharesColorWithLibraryTop
            | Filter::SharesLandTypeWith(_)
            | Filter::Unpaired
            | Filter::HasWarp
            | Filter::HasForetell
            | Filter::WasKicked
            | Filter::Warped
            | Filter::Foretold
            | Filter::Suspended
            | Filter::Goaded
            | Filter::Renowned
            | Filter::Suspected
            | Filter::Prepared
            | Filter::RingBearer(_)
            | Filter::FaceDown
            | Filter::Transformed
            | Filter::Nameless
            | Filter::Saddled
            | Filter::HasDealtDamage
            | Filter::HasDealtCombatDamage
            | Filter::DealtDamageAsSourceThisTurn
            | Filter::DealtDamageByMatchingThisTurn(_)
            | Filter::ControlledByDealtCombatDamageBy { .. }
            | Filter::BlockedOrBlockedByMatchingThisTurn(_)
            | Filter::DealtCombatDamageToYouThisTurn
            | Filter::DealtDamageToYouThisTurn
            | Filter::EnteredSinceYourLastTurnEnded
            | Filter::EnteredUnderYouThisTurn
            | Filter::PutPlusOneCounterOnThisTurn
            | Filter::PutCounterOnThisTurn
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
            | Filter::CountersAtLeast(..)
            | Filter::HasUnearth
            | Filter::HasLevelUp
            | Filter::HasModular
            | Filter::HasAdventure
            | Filter::EnchantsCreature
            | Filter::DoubleFaced
            | Filter::Modal
            | Filter::CastFrom(_)
            | Filter::Historic
            | Filter::CrewedByThisThisTurn
            | Filter::CrewedOrSaddledThisThisTurn
            | Filter::CrewedThisThisTurn
            | Filter::InCombatWith(..)
            | Filter::BlockedThisTurn
            | Filter::PutIntoGraveyardThisCombat
            | Filter::PutIntoGraveyardThisTurn { .. }
            | Filter::DiscardedByYouThisTurn
            | Filter::DealtDamageByThisThisTurn
            | Filter::Modified
            | Filter::Equipped
            | Filter::EquippedWith(_)
            | Filter::Enchanted { .. }
            | Filter::EnchantedByYou
            | Filter::EnchantedByAnother
            | Filter::SharesCreatureTypeWithThis
            | Filter::HasActivatedAbility
            | Filter::HasNonManaActivatedAbility
            | Filter::HasTapAbility
            | Filter::RepresentedByCard
            | Filter::HasManaAbility
            | Filter::CouldProduceColorless
            | Filter::WithToxic
            | Filter::NoAbilities
            | Filter::Chosen(_)
            | Filter::ChosenNumberIs(_)
            | Filter::Targets { .. }
            | Filter::ActivatedThisTurn
            | Filter::SharesCardTypeWith(_)
            | Filter::SharesCreatureTypeWithObjects(_)
            | Filter::SharesColorWithObjects(_)
            | Filter::SharesOneOf(..)
            | Filter::CouldBeTargetedBy(_)
            | Filter::SpellCastOrdinalThisTurn(_)
            | Filter::EnchantableByAll(_)
            | Filter::CouldEnchant(_)
            | Filter::SharesColorWithThis => combined(self, s, t, slot, you, words, wide),
        }
    }
}

/// The number a [`Filter::Stat`] compares with: its printed number, or else `x`, which the
/// filter's reader evaluated for it (the spell's X, the source's power or an amount), or the
/// tested object's own power, which `own_power` looks up. The base power of an object read by its
/// printed characteristics alone is its power, and [`combined`] reads any other's. A
/// negative number compares as one (see [CR 107.1b]): "If a calculation or comparison needs to
/// use a negative value, it does so."
///
/// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
#[inline]
pub(super) fn stat_value(value: StatValue, x: u32, own_power: impl FnOnce() -> i64) -> i64 {
    match value {
        StatValue::Number(n) => i64::from(n),
        StatValue::OwnPower | StatValue::BasePower => own_power(),
        StatValue::XPlus(n) => i64::from(x) + i64::from(n),
        StatValue::X | StatValue::SourcePower | StatValue::Amount(_) => i64::from(x),
        StatValue::Odd | StatValue::Even => unreachable!("`parity_holds` reads these"),
        StatValue::ControllerGraveyardCount => unreachable!("only a target's filter reads it"),
    }
}

/// Tests a card that a wish could bring in. No zone effects or status apply here
/// (see [CR 400.11c]). A split card has the combined printed characteristics of both
/// halves (see [CR 709.4]), while a double-faced card has its front face (see [CR 712.6a]).
///
/// [CR 400.11c]: https://yawgatog.com/resources/magic-rules/#R40011c
/// [CR 709.4]: https://yawgatog.com/resources/magic-rules/#R7094
/// [CR 712.6a]: https://yawgatog.com/resources/magic-rules/#R7126a
pub fn matches_outside(filter: &Filter, card: &CardDef, owner: Seat, words: &Words, x: u8) -> bool {
    let back = card.shape.is_split().then(|| card.face(FaceIx::BACK));
    let double_faced = card.shape.is_double_faced();
    matches_printed(
        filter,
        card.front(),
        back,
        double_faced,
        owner,
        words,
        u32::from(x),
        0,
    )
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

/// Tests printed characteristics: of `front`, joined with those of `back` where both halves
/// of a split card count. `double_faced` says whether a card read outside the game is, which no
/// face says: a face read on its own is not. `x` is the value a filter's X reads, and `x_paid` the value of X in
/// the mana cost.
#[allow(
    clippy::too_many_lines,
    clippy::too_many_arguments,
    reason = "one arm per filter"
)]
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
        Filter::Whose(players) | Filter::Owned(players) => is_for(players, owner, owner),
        Filter::Stat { stat, cmp, value } => {
            let have = match stat {
                Stat::ManaValue => i64::try_from(mana_value()).unwrap_or(i64::MAX),
                Stat::Power | Stat::BasePower => i64::from(front.power.unwrap_or(0)),
                Stat::Toughness => i64::from(front.toughness.unwrap_or(0)),
                Stat::PowerPlusToughness => {
                    i64::from(front.power.unwrap_or(0)) + i64::from(front.toughness.unwrap_or(0))
                }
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
        Filter::HasFlashback => combined::prints_flashback(front),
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
        Filter::HasCycling => on_either(front, back, prints_cycling),
        Filter::HasMutate => front.has_mutate(),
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
        Filter::HasManaAbility => on_either(front, back, activated::prints_mana),
        Filter::Historic => on_either(front, back, combined::prints_historic),
        Filter::Named(name) => front.name == name || back.is_some_and(|f| f.name == name),
        Filter::Not(f) => !passes(f),
        Filter::All(fs) => fs.iter().all(passes),
        Filter::AnyOf(fs) => fs.iter().any(passes),
        Filter::Attacking
        | Filter::CouldProduceColorless
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingAlone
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
        | Filter::HasDealtCombatDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredSinceYourLastTurnEnded
        | Filter::EnteredUnderYouThisTurn
        | Filter::PutPlusOneCounterOnThisTurn
        | Filter::PutCounterOnThisTurn
        | Filter::AttackedThisCombat
        | Filter::ActivatedThisTurn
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
        | Filter::OneOf(_)
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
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
            | Filter::LeastOfController(..)
            | Filter::Least(..)
        | Filter::SharesNameWithAnother(_)
            | Filter::SharesCreatureTypeWith(_)
            | Filter::SharesColorWith(_)
            | Filter::SharesColorWithLibraryTop
            | Filter::SharesLandTypeWith(_)
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::Saddled
        | Filter::CrewedByThisThisTurn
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
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        // A card that is no spell on the stack was not cast.
        | Filter::CastFrom(_)
        // A card that is no spell on the stack targets nothing.
        | Filter::Targets { .. }
        | Filter::InZone(_) => false,
    }
}

/// The X a reader passes a filter that asks what a spell targets ([`Filter::Targets`]): the
/// slot of the filter's source, plus one, so that an X of 0 names no source.
#[inline]
pub fn source_as_x<S: crate::ids::SlotId>(source: S) -> u32 {
    u32::try_from(source.index() + 1).expect("a slot fits in 32 bits")
}

/// The value of X that [`Filter::CrewedOrSaddledThisThisTurn`] and [`Filter::InCombatWith`] read as "it", the source of the
/// ability it is part of: [`source_as_x`] with the incarnation's low byte above it, so that a
/// source that has left still names the creatures that saddled it, and one that returned to the
/// same slot names none of them (see CR 400.7).
#[inline]
pub fn object_as_x<L: Layout>(source: crate::object::ObjectRef<L>) -> u32 {
    crate::memos::Link::to(source).as_x()
}

/// Whether every filter of a card names only players the engine reads there ([`reads`]):
/// the filters of its targets, triggers, conditions and effect data, at any depth.
pub(crate) fn reads_players_of(def: &CardDef) -> bool {
    let mut read = true;
    let mut bound_casting_player = false;
    let mut that_player = 0;
    let mut enchanted = 0;
    let mut extreme_life = 0;
    let mut active_opponent = 0;
    def.filters(&mut |filter| {
        // The walk visits this comparison before its amount. The supported count
        // contains one controller filter, which the casting rule reads for the caster.
        if let Filter::Stat {
            cmp: Comparison::MoreThan | Comparison::AtMost,
            value: StatValue::Amount(amount),
            ..
        } = filter
        {
            bound_casting_player = amount.casters_permanents().is_some();
        } else if let Filter::AttackingPlayer(Players::Enchanted)
        | Filter::Whose(Players::Enchanted)
        | Filter::Owned(Players::Enchanted) = filter
        {
            enchanted += 1;
        } else if let Filter::AttackingPlayer(players) = filter {
            read &= reads(players);
        } else if let Filter::ProtectedBy(players) = filter {
            that_player += usize::from(**players == Players::ThatPlayer);
            read &= reads(players) || **players == Players::ThatPlayer;
        } else if !bound_casting_player
            && let Filter::Whose(Players::ThatPlayer | Players::EachOther(Players::ThatPlayer))
            | Filter::Owned(Players::ThatPlayer) = filter
        {
            that_player += 1;
        } else if *filter == Filter::ACTIVE_OPPONENT {
            active_opponent += 1;
        } else if let Filter::Whose(Players::LeastLife | Players::MostLife) = filter {
            extreme_life += 1;
        } else if let Filter::Whose(players) | Filter::Owned(players) = filter {
            read &= std::mem::take(&mut bound_casting_player)
                || reads(players)
                || matches!(
                    players,
                    Players::Chosen
                        | Players::DefendingPlayer
                        // The card's own checks let only a resolving instruction's set say it.
                        | Players::DealtCombatDamageByThisThisTurn
                        // Only a player target says it, which reads the tally itself.
                        | Players::LostLifeThisTurn
                )
                || matches!(filter, Filter::Owned(Players::Target(_)));
        }
    });
    read && (that_player == 0
        || that_player
            == that_player_in_targets(def)
                + that_player_among_milled(def)
                + that_player_of_what_left(def))
        && (enchanted == 0 || enchanted == players::enchanted_in_statics(def))
        && (active_opponent == 0 || active_opponent == players::active_opponent_targets(def))
        && (extreme_life == 0 || extreme_life == players::extreme_life_choices(def))
}

/// How many sets of `def` are "a card that player milled this way" ([`Objects::Milled`] owned by
/// [`Players::ThatPlayer`]), which only a resolving instruction says: its scene finds the player.
fn that_player_among_milled(def: &CardDef) -> usize {
    let mut found = 0;
    def.walk(&mut |node| {
        found += usize::from(matches!(
            node,
            vellum_card::Node::Objects(Objects::Matching(
                Objects::Milled,
                Filter::Owned(Players::ThatPlayer)
            ))
        ));
    });
    found
}

/// How many filters of `def` ask what "that player" controlled of what a resolution destroyed or
/// exiled ([`vellum_card::Amount::PowerExiledMatching`]), which its scene reads as the player of
/// an [`vellum_card::Effect::ForEachPlayer`].
fn that_player_of_what_left(def: &CardDef) -> usize {
    let mut found = 0;
    def.walk(&mut |node| {
        if let vellum_card::Node::Amount(
            vellum_card::Amount::DestroyedMatching(filter)
            | vellum_card::Amount::PowerExiledMatching(filter),
        ) = node
        {
            filter.walk(&mut |node| {
                found += usize::from(matches!(
                    node,
                    vellum_card::Node::Filter(Filter::Whose(Players::ThatPlayer))
                ));
            });
        }
    });
    found
}

/// How many filters of the targets of `def`'s triggered abilities name "that player"
/// ([`Filter::reads_carried_player`]). Choosing and checking those targets passes the player the
/// ability carries, and no other reader of a filter does.
fn that_player_in_targets(def: &CardDef) -> usize {
    let mut found = 0;
    let abilities = (def.faces.iter()).flat_map(|face| face.abilities.iter().chain(face.grants));
    for ability in abilities.filter(|ability| ability.trigger().is_some()) {
        let modes = (ability.modes().into_iter()).flat_map(|modal| modal.modes.iter());
        for spec in (ability.targets().iter()).chain(modes.flat_map(|mode| mode.targets.iter())) {
            // "Target players other than that player".
            found += usize::from(
                spec.kind == vellum_card::TargetKind::Player
                    && spec.filter == Filter::Whose(&Players::EachOther(&Players::ThatPlayer)),
            );
            spec.filter.walk(&mut |node| {
                found += usize::from(matches!(
                    node,
                    vellum_card::Node::Filter(
                        Filter::Whose(Players::ThatPlayer)
                            | Filter::Owned(Players::ThatPlayer)
                            | Filter::ProtectedBy(Players::ThatPlayer)
                    )
                ));
            });
        }
    }
    found
}
