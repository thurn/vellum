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
mod common;
mod counted;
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
mod printed;
mod rebound;
mod select;
mod shared;
mod split_second;
mod suspend;
mod targeted_by;
mod toxic;
mod warp;
pub use parity::parity_holds;
pub use targeted_by::reads_targeting_abilities;

pub use vellum_card::Filter;
use vellum_card::phrases::{ACTIVE_PLAYER, DEFENDING_PLAYERS};
use vellum_card::{CardDef, ChosenKind, Comparison, Objects, Players, StatValue, Words, Zone};

pub use self::activated::is_mana as is_mana_ability;
pub use self::activated::prints_one as prints_activated_ability;
pub use self::activated::prints_one_beyond_mana as prints_non_mana_activated_ability;
pub use self::activated::prints_one_with_tap as prints_tap_ability;
pub use self::activated::prints_rampage;
pub use self::activated::{
    ManaCouldProduce, install_could_produce, prints_colorless_mana,
    prints_mana as prints_mana_ability,
};
pub use self::aimed::ability_targets;
pub(crate) use self::amounts::reads_mana_value_of;
use self::combined::combined;
pub use self::combined::{
    attacks_one_of, creature_types, subtypes_share_creature_type, targets_match,
};
pub(crate) use self::combined::{passes_so_far, printed_flashback};
use self::common::{controlled_by, derived_of, needs_layers, types_of};
pub(crate) use self::cycling::has_own_cycling;
pub use self::cycling::prints_cycling;
pub use self::foretell::{foretold_you_own, prints_foretell};
pub use self::kicked::prints_kicker;
pub use self::mana_cost::{
    face_cost_has_color, mana_cost_has_color, mana_cost_has_phyrexian, mana_cost_has_x,
    mana_cost_is,
};
pub(crate) use self::names::AllNames;
pub use self::names::{Names, UNLISTED_NAME, count_different, different_names, same_name};
pub use self::no_abilities::prints_casting_ability;
pub use self::no_abilities::prints_none as prints_no_abilities;
pub use self::own_abilities::{
    has_counter_keyword, prints_commander_keyword, prints_counter_keyword,
    prints_cumulative_upkeep, prints_level_up, prints_modular,
};
pub use self::players::{enchanted_as_x, is_for_team, is_for_without_teams, names_as_x, reads};
use self::players::{is_for_x, owned, owned_by_controller};
pub use self::printed::{matches_cast_face, matches_cast_face_counting, matches_outside};
pub use self::shared::shares_one_of;
pub use self::toxic::prints_toxic;
use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::state::{Flag, State};
use crate::table::GameTable;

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
    ) -> Bitboard<L::Slot>;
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

    #[inline]
    fn select_x<L: Layout>(
        &self,
        s: &State<L>,
        t: &GameTable,
        within: Bitboard<L::Slot>,
        you: Seat,
        words: &Words,
        x: u32,
    ) -> Bitboard<L::Slot> {
        select::select(self, s, t, within, you, words, x)
    }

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
            Filter::Types(types) => types_of(s, t, slot).intersects(types),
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
                        let printed = &s.definition(slot).face(t).subtypes;
                        printed.names(subtype, &s.words_of(slot))
                    }
                }
            }
            Filter::Keywords(keywords) => s.keywords(t, slot).matches(keywords),
            // Its colors now, which on the stack include those an effect gave the spell (see CR 105.3).
            Filter::ColorWords(colors) => s.colors(t, slot).intersects(colors.read(words)),
            // The object's colors after characteristic-defining abilities (see CR 105.2c), so a
            // card with devoid is colorless wherever it is.
            Filter::Colorless => s.colors(t, slot).is_empty(),
            Filter::Colored => !s.colors(t, slot).is_empty(),
            Filter::ColorNotedInDraft(card) => s
                .colors(t, slot)
                .intersects(t.draft_notes(you, card).colors),
            Filter::CreatureTypeNotedInDraft(card) => {
                t.noted_draft_type(you, card, s.subtypes_now(t, slot))
            }
            Filter::CreatureTypeCountAtLeast(n) => {
                s.subtypes_now(t, slot).has_creature_types(t.subtypes(), n)
            }
            // See CR 105.2b: "A multicolored object is two or more of the five colors."
            Filter::Multicolored => s.colors(t, slot).is_multicolored(),
            // See CR 105.2a, see CR 105.2b: exact count of colors.
            Filter::ColorCount(n) => s.colors(t, slot).0.count_ones() == u32::from(n),
            Filter::Whose(players) => controlled_by(s, slot, players, you, x),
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
            Filter::CastThisTurnByYou => s.cast_this_turn_by(slot, you),
            Filter::AttackedThisTurn => s.tracked(crate::trackers::Tracker::AttackedThisTurn, slot),
            Filter::AttackedOrBlockedSinceYourLastUpkeep => {
                s.attacked_or_blocked_since_upkeep(slot, you)
            }
            Filter::AttackedThisCombat => s.attacked_this_combat(slot),
            Filter::EnteredThisTurn => s.tracked(crate::trackers::Tracker::EnteredThisTurn, slot),
            Filter::CameUnderControlThisTurn => s.came_under_control_this_turn(slot),
            Filter::WithCounter(Some(kind)) => !s.counters_of(slot, kind).is_zero(),
            Filter::WithCounter(None) => s.counters(slot).any(),
            Filter::Stickered(kind) => s.is_stickered(slot, kind),
            Filter::Token => o.is_token_permanent(),
            // See CR 903.3d: "If an effect refers to a commander in a specific zone, it refers
            // to a card in that zone that is a commander." The candidates are the zone's already.
            // A merged or melded permanent is one by any of its cards.
            Filter::Commander => s.holds_commander(slot),
            // A face-down permanent's name is the empty string, which no card names.
            Filter::Named(name) => s.is_named(t, slot, name),
            Filter::NameNotedInDraft(card) => {
                (t.draft_notes(you, card).names.iter()).any(|name| s.is_named(t, slot, name))
            }
            // The name it has now (see CR 201.2), so a copy counts and a face-down one doesn't.
            Filter::NameFirstPrintedIn(set) => {
                set.names.iter().any(|name| s.is_named(t, slot, name))
            }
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
            // A target's "with the same name as this creature": X is the ability's source.
            Filter::SameNameAs(vellum_card::Objects::This) => {
                names::shares_with_source(s, t, slot, x)
            }
            // A target's "with the same name as a card exiled with this": X is the ability's
            // source.
            Filter::SameNameAs(vellum_card::Objects::ExiledWithThis) => {
                s.named_as_exiled_with_x(t, slot, x)
            }
            // "Aura attached to a creature": what it is attached to is read with its own
            // controller and types (see CR 303.4e). An Aura that enchants a player is attached
            // to no object (see CR 303.4b).
            Filter::AttachedTo(&vellum_card::Objects::All {
                zone: vellum_card::Zone::Battlefield,
                filter: ref host,
            }) => o
                .attached_to()
                .is_some_and(|on| host.matches_wide(s, t, on, you, words, wide)),
            // Only a resolution names the other objects or chooses a name, and its interpreter
            // reads them itself (`vellum_rules`' `Scene::passing`): here there is no object
            // or name to compare with.
            Filter::SameNameAs(_)
            | Filter::SameNameAsSplicedOnto(_)
            | Filter::OneOf(_)
            | Filter::CreatedWithThis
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
            | Filter::GreatestAmong(..)
            | Filter::ControllerControls(_)
            | Filter::ControllerHasAtMost(..)
            | Filter::LeastOfController(..)
            | Filter::Least(..)
            | Filter::AttackingYouOrYourPlaneswalkers
            | Filter::AttackingPlayerOrPlaneswalkers(_)
            | Filter::AttackingAlone
            | Filter::AttackingAnotherPlayerThan(_)
            | Filter::AttackingPlayer(_)
            | Filter::ProtectedBy(_)
            | Filter::SharesNameWithAnother(_)
            | Filter::SharesCreatureTypeWith(_)
            | Filter::SharesColorWith(_)
            | Filter::SharesColorWithLibraryTop
            | Filter::SharesMostCommonColor
            | Filter::SharesColorWithLastSpellCast
            | Filter::SharesColorWithActivationMana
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
            | Filter::AttackedYouThisTurn
            | Filter::DealtDamageToYouThisTurn
            | Filter::EnteredSinceYourLastTurnEnded
            | Filter::EnteredUnderYouThisTurn
            | Filter::PutPlusOneCounterOnThisTurn
            | Filter::PutCounterOnThisTurn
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
            | Filter::CountersAtLeast(..)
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
            | Filter::Historic
            | Filter::CrewedByThisThisTurn
            | Filter::BandedWithThis
            | Filter::CrewedOrSaddledThisThisTurn
            | Filter::CrewedThisThisTurn
            | Filter::InCombatWith(..)
            | Filter::AttackingSameAs(_)
            | Filter::CouldHaveAttackedThisTurn
            | Filter::BlockedThisTurn
            | Filter::EnlistedThisCombat
            | Filter::TurnedUpThisTurn
            | Filter::Past(_)
            | Filter::PutIntoGraveyardThisCombat
            | Filter::PutIntoGraveyardThisTurn { .. }
            | Filter::DiscardedByYouThisTurn
            | Filter::ExiledWithCardsNamed(_)
            | Filter::GraveArrival(_)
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
            | Filter::HasRampage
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
            | Filter::PaidWithManaFrom(_)
            | Filter::SpellCastOrdinalThisTurn(_)
            | Filter::LastCardDrawnThisTurn
            | Filter::TargetedByAbilityOf(_)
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
        // Read of an object by its printed characteristics alone, which has no counters.
        StatValue::OwnCounters(_) => 0,
        StatValue::TriggeringPower => unreachable!("`combined` reads it"),
        StatValue::ControllerGraveyardCount => unreachable!("only a target's filter reads it"),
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
    let mut who_chose = 0;
    let mut of_a_pair = 0;
    let mut chosen_among = 0;
    let mut active_opponent = 0;
    let mut targeted = 0;
    let mut seated_beside = 0;
    let mut other_than_owner = 0;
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
        } else if let Filter::AttackingPlayer(Players::Enchanted | Players::Chosen)
        | Filter::Whose(Players::Enchanted)
        | Filter::Owned(Players::Enchanted) = filter
        {
            enchanted += 1;
        } else if let Filter::Whose(Players::WhoChose(_)) = filter {
            who_chose += 1;
        } else if let Filter::Whose(Players::OneOfChosen | Players::OtherChosen) = filter {
            of_a_pair += 1;
        } else if let Filter::AttackingPlayerOrPlaneswalkers(players) = filter {
            read &= reads(players);
        } else if let Filter::AttackingPlayer(players) = filter {
            read &= reads(players) || filter.attacks_a_player_an_ability_finds();
        } else if let Filter::ProtectedBy(players) = filter {
            that_player += usize::from(**players == Players::ThatPlayer);
            read &= reads(players) || **players == Players::ThatPlayer;
        } else if !bound_casting_player
            && let Filter::Whose(Players::ThatPlayer | Players::EachOther(Players::ThatPlayer))
            | Filter::Owned(Players::ThatPlayer) = filter
        {
            that_player += 1;
        } else if let Filter::Whose(Players::Target(_)) = filter {
            targeted += 1;
        } else if *filter == Filter::ACTIVE_OPPONENT {
            active_opponent += 1;
        } else if let Filter::Whose(
            Players::LeastLife | Players::MostLife | Players::EachOther(Players::You),
        ) = filter
        {
            chosen_among += 1;
        } else if let Filter::Whose(Players::NextSeated(..)) = filter {
            seated_beside += 1;
        } else if let Filter::Whose(Players::EachOther(Players::OwnerOf(Objects::This))) = filter {
            other_than_owner += 1;
        } else if let Filter::Whose(players) | Filter::Owned(players) = filter {
            read &= std::mem::take(&mut bound_casting_player)
                || reads(players)
                || matches!(
                    **players,
                    Players::Chosen
                        | Players::DefendingPlayer
                        // The card's own checks let only a resolving instruction's set say it.
                        | Players::DealtCombatDamageByThisThisTurn
                        // Only a player target says it, which reads the tally itself.
                        | Players::AttackedThisTurn
                        | Players::LostLifeThisTurn
                        // Only a player target says it too, which reads the source's memory.
                        | Players::DealtDamageByThis
                )
                || matches!(
                    filter,
                    Filter::Owned(Players::Target(_)) | Filter::Whose(Players::ControllerOf(_))
                )
                || *filter == Filter::Whose(&DEFENDING_PLAYERS)
                || *filter == Filter::Whose(&ACTIVE_PLAYER);
        }
    });
    read && (that_player == 0
        || that_player
            == that_player_in_targets(def)
                + that_player_among_milled(def)
                + that_player_among_choices(def)
                + that_player_of_what_left(def)
                + that_player_putting_counters(def)
                + players::players_in_protections(def, false))
        && (enchanted == 0 || enchanted == players::enchanted_in_statics(def))
        && (who_chose == 0 || who_chose == players::who_chose_in_statics(def))
        && (of_a_pair == 0 || of_a_pair == players::pairs_in_replaced_damage(def))
        && (targeted == 0 || targeted == players::players_in_protections(def, true))
        && (active_opponent == 0 || active_opponent == players::active_opponent_targets(def))
        && (seated_beside == 0 || seated_beside == players::seated_beside_in_targets(def))
        && (other_than_owner == 0 || other_than_owner == players::other_than_owner_targets(def))
        && (chosen_among == 0 || chosen_among == players::chosen_among_choices(def))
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

/// How many filters of `def` ask for a permanent that "that player" owns, among those an instruction
/// has a player choose from ([`vellum_card::Effect::Choose`]): "they shuffle another creature they
/// own into their library". The resolving instruction's scene finds the player.
fn that_player_among_choices(def: &CardDef) -> usize {
    let found = std::cell::Cell::new(0);
    let abilities = (def.faces.iter()).flat_map(|face| face.abilities.iter().chain(face.grants));
    for ability in abilities {
        let vellum_card::Behavior::Data(effect) = ability.body() else {
            continue;
        };
        effect.any(&|instruction| {
            if let vellum_card::Effect::Choose {
                among:
                    Objects::All {
                        zone: vellum_card::ids::Zone::Battlefield,
                        filter,
                    },
                ..
            } = instruction
            {
                filter.walk(&mut |node| {
                    found.set(
                        found.get()
                            + usize::from(matches!(
                                node,
                                vellum_card::Node::Filter(Filter::Owned(Players::ThatPlayer))
                            )),
                    );
                });
            }
            false
        });
    }
    found.get()
}

/// How many filters of `def` ask for a permanent of the player who puts counters on it
/// ([`vellum_card::Trigger::is_on_putters_own`]): "puts one or more counters on a creature they
/// control". The matcher of counters put passes that player.
fn that_player_putting_counters(def: &CardDef) -> usize {
    let mut found = 0;
    let abilities = (def.faces.iter()).flat_map(|face| face.abilities.iter().chain(face.grants));
    for trigger in abilities.filter_map(vellum_card::Ability::trigger) {
        if !trigger.is_on_putters_own() {
            continue;
        }
        if let vellum_card::Subject::A(filter) | vellum_card::Subject::Another(filter) =
            &trigger.subject
        {
            filter.walk(&mut |node| {
                found += usize::from(matches!(
                    node,
                    vellum_card::Node::Filter(
                        Filter::Whose(Players::ThatPlayer) | Filter::Owned(Players::ThatPlayer)
                    )
                ));
            });
        }
    }
    found
}

/// How many filters of `def` ask what "that player" controlled of what a resolution destroyed,
/// sacrificed or exiled ([`vellum_card::Amount::PowerExiledMatching`]), which its scene reads as the player of
/// an [`vellum_card::Effect::ForEachPlayer`].
fn that_player_of_what_left(def: &CardDef) -> usize {
    let mut found = 0;
    def.walk(&mut |node| {
        if let vellum_card::Node::Amount(
            vellum_card::Amount::DestroyedMatching(filter)
            | vellum_card::Amount::SacrificedMatching(filter)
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
