//! What can make mana: the sources a player's mana abilities form, in classes of
//! interchangeable permanents.
//!
//! Implements: CR 302.6, CR 702.10c

mod alternative;
mod changes;
mod costly;
mod fixed;
mod limited;
mod production;
mod restricted;
mod riders;
mod split;
mod supply;
mod untap;
mod watched;

pub(crate) use alternative::is_alternative;
pub(in crate::mana) use alternative::{
    abilities_if, alternative_ability, has_abilities_if, is_granted_alternative,
    may_be_sacrificed_for_mana, may_sacrifice_for_mana, sacrifice_alternative,
};
use changes::CHANGES;
pub(crate) use changes::{ByChanges, used_up};
pub use production::mana_contribution;
use production::{Production, SourceScan};
pub(super) use production::{
    amount_alternatives, is_merged_costly, is_merged_restricted, may_have_rich_mana,
    needs_change_scan, sacrifice_without_tap, source, source_unless_changed,
};
pub(crate) use supply::colors_available;
pub(super) use untap::{can_untap, has_untap_ability};

use crate::bitboard::Bitboard;
#[cfg(doc)]
use crate::card::ManaColor;
use crate::card::Types;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue, Small, Table};
use crate::state::{Derived, State};
use crate::table::{Capability, FaceFacts, GameTable};
use vellum_kernel::mana_memory::REMEMBERED_MANA;
use vellum_kernel::stacks::TokenMultiplicity as _;

use super::firsts::Firsts;
use super::remembered::{self, Paying, has_restricted};
use super::rich::Extra;
use super::solver::{PlanRef, RememberedSet};
use super::{CLASSES, KINDS, Taps};
pub(super) use split::capacity;
use split::{link_twins, push_stack, twin_count};

/// Interchangeable sources: the same mana, and nothing else to do with them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(super) struct Class<L: Layout = Small> {
    /// The kinds of mana each makes, a bit per [`ManaColor`].
    pub(super) kinds: u8,
    pub(super) amount: u8,
    /// The flexibility rank (§10): fewer kinds first, then sources with no other ability, then
    /// sources that are not creatures, and sources a plan consumes last. Lower ranks are tapped first.
    pub(super) rank: u8,
    /// How many members are in `members`, kept beside it so `count()` is a byte load.
    pub(super) count: u8,
    pub(super) members: Bitboard<L::Slot>,
    /// The first card among the members, by [`GameTable::source_order`], which orders
    /// classes of one rank.
    pub(super) least: crate::query::DefinitionKey<L::Card>,
    /// Bit flags: [`CLASS_CONSUMED`], [`CLASS_RESTRICTED`], [`CLASS_RIDER`], [`CLASS_COSTLY`],
    /// [`CLASS_HAND`], [`CLASS_SPLIT`], [`CLASS_ALTERNATIVE`].
    pub(super) flags: u8,
    /// Of a restricted class, the class of the same member's unrestricted mana, if it has
    /// one, and of that class, the restricted one: tapping the permanent for one leaves it
    /// tapped for the other. Likewise of a consumed class whose member also taps for mana
    /// without being sacrificed ([`sacrifice_alternative`]), and of that other class. Likewise
    /// of the class of the larger amount of a source whose mana abilities make two amounts
    /// ([`CLASS_ALTERNATIVE`]), and of the class of its smaller amount. [`NO_TWIN`] for none: a byte, so that the class stays 40 bytes, which a plan's search
    /// copies.
    pub(super) twin: u8,
}

// A plan's search copies classes: they stay 40 bytes, and what the rich path needs of a
// source goes in [`Sources::extras`].
const _: () = assert!(size_of::<Class<Small>>() == 40);

pub(super) const CLASS_CONSUMED: u8 = 1;
const CLASS_RESTRICTED: u8 = 2;
const CLASS_RIDER: u8 = 4;
/// Its members' mana ability does more than add mana ([`crate::table::is_costly`]), as "This
/// land deals 2 damage to you." says: a plan taps it only where the other sources cannot pay.
const CLASS_COSTLY: u8 = 8;
/// Cards in the payer's hand whose mana ability exiles them (`mana::hand`): consumed too.
pub(super) const CLASS_HAND: u8 = 16;
/// One of the classes that a single slot's stack of more than 255 tokens is split into
/// ([`push_stack`]). No other source joins such a class: a payment takes a class's taps from
/// its members in card order, counting each member's whole stack, so a second slot beside a
/// part of a stack could be tapped for the part's taps while the stack's other classes tap
/// the same tokens again.
const CLASS_SPLIT: u8 = 32;
/// The class of the larger amount of a source whose mana abilities for {T} alone make two
/// different amounts ([`amount_alternatives`]), as Ancient Tomb under Yavimaya, Cradle of
/// Growth taps for {G} or for {C}{C}. Its twin ([`Class::twin`]) is the class of the smaller
/// amount, and a plan taps the source for one or the other.
const CLASS_ALTERNATIVE: u8 = 64;
/// A consumed class whose mana ability also requires `{T}`, as Svyelunite Temple's
/// "{T}, Sacrifice this land: Add {U}{U}.": its twin is the class of the source's `{T}` mana,
/// and a plan taps the source for one or the other. A consumed class whose mana ability does
/// not tap, as an Eldrazi Spawn under Cryptolith Rite, lacks this flag and is not a twin, so
/// a plan may tap the source first and sacrifice it afterwards.
const CLASS_SHARED_TAP: u8 = 128;
/// The flags of a class whose taps count against its twin's ([`Class::is_twin`]).
const TWIN_FLAGS: u8 = CLASS_RESTRICTED | CLASS_SHARED_TAP | CLASS_ALTERNATIVE;

/// [`Class::twin`] of a class with none.
pub(super) const NO_TWIN: u8 = u8::MAX;

impl<L: Layout> Class<L> {
    #[inline]
    pub(super) fn count(&self) -> u8 {
        self.count
    }

    #[inline]
    pub(super) fn is_consumed(&self) -> bool {
        self.flags & CLASS_CONSUMED != 0
    }

    #[inline]
    pub(super) fn is_restricted(&self) -> bool {
        self.flags & CLASS_RESTRICTED != 0
    }

    #[inline]
    pub(super) fn has_rider(&self) -> bool {
        self.flags & CLASS_RIDER != 0
    }

    #[inline]
    pub(super) fn is_costly(&self) -> bool {
        self.flags & CLASS_COSTLY != 0
    }

    /// Whether its members are cards in the payer's hand, not permanents (`mana::hand`).
    #[inline]
    pub(super) fn is_hand(&self) -> bool {
        self.flags & CLASS_HAND != 0
    }

    /// Whether `mult` more sources fit: a plan counts a class's taps in a `u8`, so sources past
    /// 255 interchangeable ones, whether from many slots or from one stack of tokens, form
    /// another class. A part of a split stack takes no other source ([`CLASS_SPLIT`]).
    #[inline]
    pub(super) fn has_room(&self, mult: u64) -> bool {
        // Only a layout with stacks splits one, and there a class holds one source at a time.
        (!L::Multiplicity::SUPPORTED || self.flags & CLASS_SPLIT == 0)
            && mult <= u64::from(u8::MAX - self.count)
    }

    /// Whether it is a restricted, consumed or alternative class ([`CLASS_ALTERNATIVE`]) whose
    /// member has another class: its taps are counted with that class's.
    pub(super) fn is_twin(&self) -> bool {
        (self.flags & TWIN_FLAGS != 0) && self.twin != NO_TWIN
    }

    /// Whether it is the class of the larger amount of a source whose mana abilities make two
    /// amounts ([`CLASS_ALTERNATIVE`]).
    #[inline]
    pub(super) fn is_alternative(&self) -> bool {
        self.flags & CLASS_ALTERNATIVE != 0
    }

    /// The class of the same member's other mana, if it has one ([`Class::twin`]).
    pub(super) fn twin(&self) -> Option<u8> {
        (self.twin != NO_TWIN).then_some(self.twin)
    }
}

/// A player's untapped sources, by class in rank order.
#[derive(Clone, Debug, Default)]
#[allow(clippy::struct_excessive_bools)]
pub(crate) struct Sources<L: Layout = Small> {
    pub(super) classes: L::Queue<Class<L>, CLASSES>,
    /// Accepted remembered mana, with each entry's place in the pool, its [`ManaColor`]
    /// index and whether its restriction has a rider.
    remembered: L::Queue<(u8, u8, bool), REMEMBERED_MANA>,
    restricted: bool,
    /// Whether any mana activation sacrifices its source.
    pub(super) has_consumed: bool,
    /// Whether any mana activation untaps its source (`{Q}`, see CR 107.6).
    pub(super) has_untap: bool,
    /// Whether any class makes more than one mana per tap.
    pub(super) has_several: bool,
    /// Whether any class is costly ([`Class::is_costly`]), and then what tapping each costly
    /// class's source costs its controller in life and the life they have
    /// ([`costly::LifePrices`]).
    pub(super) costly: Option<Box<costly::LifePrices>>,
    /// Whether a class is restricted, a source has twin classes ([`Class::twin`]) or the pool
    /// holds mana that remembers the payment accepts ([`Sources::has_memory`]), found once as
    /// the sources are.
    memory: bool,
    /// Bit `i` is set if `remembered[i]` has a rider.
    rider_remembered: RememberedSet,
    /// The entries of `remembered` before entry `i` that are the same mana as it: one color,
    /// restriction and source ([`Sources::spends_in_order`]).
    same_before: L::Queue<RememberedSet, REMEMBERED_MANA>,
    /// Bit `i` is set if `classes[i]` has a rider (for `i < 32`).
    rider_classes: u32,
    /// Whether each mana with a rider does its own thing to the spell, so that plans that spend
    /// more of it differ ([`Paying::counts_riders`]).
    counts_riders: bool,
    /// What the rich path plans with beside the classes (`mana::rich`): empty otherwise.
    pub(super) extras: Vec<Extra<L>>,
    /// The life `extras` may take together, where the player has too little for all their
    /// activations that take life ([`Extra::bound`]). `None` where life bounds nothing.
    pub(super) life: Option<u64>,
    /// The energy `extras` may take together, as [`Sources::life`] is the life.
    pub(super) energy: Option<u64>,
    /// The most exchanges of mana (`mana::rich`'s unlimited abilities) a payment may make, where
    /// a search bounds them.
    pub(super) exchanges: Option<u64>,
    /// Whether a payment may activate again one exhaust ability activated before, before any
    /// other ([`super::limits::ExhaustUse::Again`]).
    pub(super) reuses: bool,
    /// Whether a payment may still activate the first ability of an artifact this turn, where that
    /// one costs less ([`super::firsts`]).
    pub(super) firsts: Firsts,
    /// Which sources make mana that the spell paid for counts by what made it
    /// ([`Paying::marks`]). `None` for any other payment.
    pub(super) watched: Option<Box<watched::Watched>>,
    /// What few payments ask of the player's mana ([`limited::Apart`]). `None` for any other.
    apart: Option<Box<limited::Apart<L>>>,
}

pub(super) use super::limits::allowed;

/// Whether the source in `slot`, which [`source`] found makes one mana at a time and has another
/// ability, may have mana abilities of two amounts ([`amount_alternatives`]), which [`source`]
/// reads as one mana: whether its face, whose facts are `facts`, has a mana ability that makes
/// several, or the game's cards grant mana abilities. A source that also makes restricted mana
/// stays one class, since a class has one twin.
#[inline]
pub(super) fn may_make_two_amounts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    facts: FaceFacts,
) -> bool {
    (facts.taps_for_multiple() || t.can(Capability::GrantsMana))
        && !has_restricted(s, t, slot, facts)
}

#[inline]
fn is_costly_source<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    facts: Option<FaceFacts>,
) -> bool {
    facts.is_some_and(|f| f.has_costly_mana() || is_merged_costly(s, t, slot))
}

/// The rank (§10) of a class of sources that make `kinds`, that have another ability if `other`,
/// that are creatures if `creature`, and whose mana ability does more than add mana if `costly`.
/// Of sources alike otherwise, a land is tapped before a creature, which could still attack or
/// block.
fn source_rank(kinds: u8, other: bool, creature: bool, costly: bool) -> u8 {
    if costly {
        COSTLY_RANK
    } else {
        let kinds = u8::try_from(kinds.count_ones()).expect("number of bits in a byte");
        kinds * 4 + u8::from(other) * 2 + u8::from(creature)
    }
}

/// Adds the two classes of a source whose mana abilities for {T} alone make two amounts, the
/// permanent in `slot` with `stack` tokens, as [`amount_alternatives`] found them: the class
/// of its smaller amount, and the class of its larger one, its twin ([`CLASS_ALTERNATIVE`]),
/// which counts its taps against the first's. The twin ranks no lower than the first, so that
/// a plan's search counts the first's taps before it, and neither is split.
fn push_amounts<L: Layout>(
    classes: &mut L::Queue<Class<L>, CLASSES>,
    s: &State<L>,
    slot: L::Slot,
    amounts: [(u8, u8, bool); 2],
    creature: bool,
    stack: u64,
) -> Result<(), Full> {
    let mut rank = 0;
    for (i, (kinds, amount, costly)) in amounts.into_iter().enumerate() {
        rank = rank.max(source_rank(kinds, true, creature, costly));
        let flags =
            if costly { CLASS_COSTLY } else { 0 } | if i == 1 { CLASS_ALTERNATIVE } else { 0 };
        classes.push(Class {
            kinds,
            amount,
            rank,
            count: twin_count(stack),
            members: Bitboard::single(slot),
            least: s.definition(slot).key(),
            flags,
            twin: NO_TWIN,
        })?;
    }
    Ok(())
}

/// The rank of every class whose mana ability does more than add mana, above any other source
/// a plan only taps: kinds count for at most five colors and {C}, four ranks each.
const COSTLY_RANK: u8 = 28;
// Two ranks per kind, followed by the rank reserved for costly sources.
const _: () = assert!(4 * KINDS + 4 == COSTLY_RANK as usize);

/// The rank of every class a plan consumes, above any other source's.
pub(super) const CONSUMED_RANK: u8 = COSTLY_RANK + 1;

/// The rank of every restricted class, the last: after the class of the same permanent's
/// unrestricted mana, which a plan's search counts first.
const RESTRICTED_RANK: u8 = CONSUMED_RANK + 1;

/// Whether `player` may tap the permanent in `slot`, whose derived characteristics are `d`,
/// for an ability's {T} cost now: they control it, it is untapped, and a creature has been
/// theirs since their most recent turn began ([CR 302.6]): "A creature's activated ability
/// with the tap symbol ... in its activation cost can't be activated unless the creature has
/// been under its controller's control continuously since their most recent turn began."
/// Haste lifts that ([CR 702.10c]): "If a creature has haste, its controller can activate its
/// activated abilities whose cost includes the tap symbol or the untap symbol even if that
/// creature hasn't been controlled by that player continuously since their most recent turn
/// began."
///
/// [CR 302.6]: https://yawgatog.com/resources/magic-rules/#R3026
/// [CR 702.10c]: https://yawgatog.com/resources/magic-rules/#R70210c
// Inline everywhere: every payability check asks it of each permanent its player controls.
#[allow(clippy::inline_always)]
#[inline(always)]
pub(super) fn can_tap<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    d: &Derived<L>,
) -> bool {
    let o = s.object(slot);
    d.controller == player
        && !o.is_tapped()
        && !crate::continuous::rule_change::too_new_to_tap(s, t, slot, d)
        && !crate::continuous::rule_change::tap_abilities_banned(s, t, slot)
}

/// The permanents `player` controls, in battlefield order: read from their derived
/// characteristics, which are at their places in the battlefield list. Each search for mana
/// sources leaves out those [`locked`] says.
pub(super) fn controlled<L: Layout>(
    s: &State<L>,
    player: Seat,
) -> impl Iterator<Item = (L::Slot, &Derived<L>)> + '_ {
    s.permanents_with_derived()
        .filter(move |(_, d)| d.controller == player)
}

pub(super) use crate::continuous::rule_change::{Lock, mana_locked as locked};

/// For [`Sources::of`] in a game with a mana ability that works in a hand or a card that stops
/// mana abilities: adds the classes of the cards in `player`'s hand that make mana there to
/// `out`, and combines the mana locks with the existing exclusions.
#[cold]
#[inline(never)]
fn hand_and_locked<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    exclude: Bitboard<L::Slot>,
    out: &mut Sources<L>,
) -> Result<Lock<L>, Full> {
    if t.can(Capability::HandMana) {
        super::hand::classes(s, t, player, exclude, out)?;
    }
    Ok(locked(s, t, player).excluding(exclude))
}

impl<L: Layout> Sources<L> {
    /// The usable sources `player` controls, but those in `exclude`, for a payment of what
    /// `paying` is for, and in a game whose cards have a mana ability that works in a hand or a
    /// graveyard, their cards that make mana there.
    pub(crate) fn of(
        s: &State<L>,
        t: &GameTable,
        player: Seat,
        exclude: Bitboard<L::Slot>,
        paying: Paying<L>,
    ) -> Result<Self, Full> {
        // Built in place: a copy of its classes costs every payment.
        let mut out = Sources::<L>::default();
        let exclude = if paying.refuses_sources() {
            out.limit(s, player, paying);
            exclude | paying.refused_sources(s, t, player)
        } else {
            exclude
        };
        let alternatives = t.can(Capability::SacrificeAlternative);
        let scan = SourceScan::new(s, t, player, paying);
        let order = |key: crate::query::DefinitionKey<L::Card>| t.source_order(player, key.index());
        let mut restricted_slots: L::Queue<_, 16> = Default::default();
        let mut twins = false;
        let mut any_costly = false;
        let mut rich_activations = Vec::new();
        // Before the permanents, as the cards of the hand below are.
        if scan.rich_mana && t.can(Capability::GraveyardMana) {
            super::rich::graveyard::collect_graveyard(
                s,
                t,
                player,
                exclude,
                paying,
                &mut out.extras,
            )?;
        }
        // Before the permanents, while `exclude` is read anyway: kept past their loop, it cost
        // the rollout benchmark 0.1% in a game with no such card. The sort below puts these
        // classes after every source that costs nothing to use.
        // The permanents whose mana abilities a rule change stops, once for the search, are
        // excluded with them: tested together, a game with neither card asks one AND.
        let exclude = if t.can_either(Capability::HandMana, Capability::ManaLocks) {
            hand_and_locked(s, t, player, exclude, &mut out)?
        } else {
            Lock::NONE.excluding(exclude)
        };
        if scan.rich_mana && super::shared::possible(t) {
            super::rich::repeats::shared::collect_shared(
                s,
                t,
                player,
                &exclude,
                paying,
                &mut out.extras,
            )?;
        }
        let (apart, watched) = paying.set_apart(s, t, player);
        let classes = &mut out.classes;
        for (slot, d) in controlled(s, player) {
            if exclude.stops(slot, d) {
                continue;
            }
            let found = if paying.refuses_sources() {
                limited::classify(&scan, slot, d)?
            } else {
                scan.classify(slot, d)
            };
            let (plain, makes_restricted) = match found {
                Production::Sequence => {
                    out.memory |= super::rich::collect_extra(
                        s,
                        t,
                        player,
                        slot,
                        d,
                        paying,
                        scan.firsts,
                        scan.changes.as_ref(),
                        &mut out.extras,
                        &mut rich_activations,
                    )?;
                    continue;
                }
                Production::Classes { plain, restricted } => {
                    if let Some(candidate) = restricted {
                        restricted_slots.push(candidate)?;
                    }
                    (plain, restricted.is_some())
                }
            };
            let Some((kinds, amount, other, consumed)) = plain else {
                continue;
            };
            if amount > 1 {
                out.has_several = true;
            }
            let stack = s.multiplicity(slot);
            if consumed {
                debug_assert!(!other);
                out.has_consumed = true;
                let class = Class::<L> {
                    kinds,
                    amount,
                    rank: CONSUMED_RANK,
                    count: 0,
                    members: Bitboard::single(slot),
                    least: s.definition(slot).key(),
                    flags: CLASS_CONSUMED,
                    twin: NO_TWIN,
                };
                // A Treasure also granted restricted mana is a class of its own, its twin's.
                if makes_restricted {
                    push_stack(classes, class, stack, false)?;
                    continue;
                }
                // Only permanents of one card are interchangeable when spending one: the
                // payment sacrifices whichever comes first.
                let same = |c: &Class<L>| {
                    c.is_consumed()
                        && !c.is_hand()
                        && c.has_room(stack)
                        && c.least == s.definition(slot).key()
                        && !(restricted_slots.iter()).any(|r| c.members.contains(r.slot()))
                        // Not the consumed class of a source that also taps for mana without
                        // being sacrificed, as Svyelunite Temple does: that source is the one
                        // member of a class for its other mana too. Asking the member for a
                        // mana ability that sacrifices it, as this once did, also found a
                        // Treasure's own, so every Treasure was a class of its own.
                        && !classes
                            .iter()
                            .any(|o| !o.is_consumed() && o.members == c.members)
                };
                if let Some(i) = classes.iter().position(same) {
                    let c = &mut classes.as_mut_slice()[i];
                    c.members.insert(slot);
                    c.count += u8::try_from(stack).expect("`has_room` bounds the count");
                } else {
                    push_stack(classes, class, stack, true)?;
                }
                continue;
            }
            // A source that may also sacrifice itself for mana has a consumed class of its
            // own beside its `{T}` class. When the sacrifice also requires `{T}`, the two are
            // twins (a plan activates one or the other); when it does not, a plan may tap the
            // source first (lower rank) and sacrifice it afterwards (`CONSUMED_RANK`).
            let alternative_mana = sacrifice_alternative(s, t, player, slot, alternatives);
            let twin_alternative = alternative_mana.is_some_and(|alt| alt.taps);
            if let Some(alt) = alternative_mana {
                debug_assert!(
                    !alt.taps || other,
                    "a source with a second mana ability is a class of its own"
                );
                out.has_consumed = true;
                if alt.amount > 1 {
                    out.has_several = true;
                }
                let class = Class::<L> {
                    kinds: alt.kinds,
                    amount: alt.amount,
                    rank: CONSUMED_RANK,
                    count: 0,
                    members: Bitboard::single(slot),
                    least: s.definition(slot).key(),
                    flags: CLASS_CONSUMED | if alt.taps { CLASS_SHARED_TAP } else { 0 },
                    twin: NO_TWIN,
                };
                push_stack(classes, class, stack, !alt.taps)?;
                twins |= alt.taps;
            }
            let creature = d.types.contains(Types::CREATURE);
            // Read only of a source with another ability, which a costly one is, and which one
            // whose mana abilities make two amounts is.
            let facts = other.then(|| s.definition(slot).facts(t));
            if !twin_alternative
                && amount == 1
                && facts.is_some_and(|facts| may_make_two_amounts(s, t, slot, facts))
                && let Some(amounts) = amount_alternatives(s, t, player, slot)
            {
                push_amounts(classes, s, slot, amounts, creature, stack)?;
                out.has_several = true;
                any_costly |= amounts.iter().any(|&(.., costly)| costly);
                twins = true;
                continue;
            }
            let costly = is_costly_source(s, t, slot, facts);
            // A mandatory tap can use a mana creature but not a land making the same mana.
            let other = other || apart.is_some_and(|apart| apart.contains(slot));
            let rank = source_rank(kinds, other, creature, costly);
            // A source with another ability is a class of its own: tapping it for mana
            // costs that ability, so it is never interchangeable.
            if let Some(i) = classes.iter().position(|c| {
                !other
                    && !c.is_consumed()
                    && c.kinds == kinds
                    && c.amount == amount
                    && c.rank == rank
                    && c.has_room(stack)
            }) {
                let c = &mut classes.as_mut_slice()[i];
                c.members.insert(slot);
                c.count += u8::try_from(stack).expect("`has_room` bounds the count");
                let card = s.definition(slot).key();
                if order(card) < order(c.least) {
                    c.least = card;
                }
            } else {
                let mut members = Bitboard::EMPTY;
                members.insert(slot);
                let class = Class::<L> {
                    kinds,
                    amount,
                    rank,
                    count: 0,
                    members,
                    least: s.definition(slot).key(),
                    flags: if costly { CLASS_COSTLY } else { 0 },
                    twin: NO_TWIN,
                };
                // A source with a tapping sacrifice alternative is one class beside its twin,
                // which counts its taps against this one's ([`Class::twin`]), so it is never
                // split.
                push_stack(classes, class, stack, !twin_alternative)?;
                any_costly |= costly;
            }
        }
        if scan.reads_restrictions {
            if !restricted_slots.is_empty() {
                out.restricted = restricted::restricted_classes(
                    s,
                    t,
                    player,
                    restricted_slots.as_slice(),
                    paying,
                    &mut out.classes,
                )?;
                // "{T}: Add {C}{C}." with a restriction is a source of several mana too.
                out.has_several |= (out.classes.iter()).any(|c| c.is_restricted() && c.amount > 1);
            }
            if !s.player(player).remembered_mana().is_empty() {
                out.remembered = remembered::accepted_entries(s, t, player, paying);
                out.same_before = riders::same_before(s, player, out.remembered.as_slice());
            }
            out.memory |= out.restricted || !out.remembered.is_empty();
            out.counts_riders = out.memory && paying.counts_riders(s, t);
        }
        out.memory |= twins;
        if let Some(watched) = watched {
            watched::rank_first(out.classes.as_mut_slice(), watched);
        }
        // Classes of one rank by card, never by slot, which the game's randomness chose as it
        // dealt the cards to their slots: by the first card of each in the player's own list,
        // as a class may hold several, such as Islands and a modal double-faced card's land
        // face.
        out.classes
            .as_mut_slice()
            .sort_by_key(|c| (c.rank, order(c.least)));
        if out.restricted || twins {
            link_twins(out.classes.as_mut_slice());
        }
        if any_costly {
            out.costly = Some(Box::new(costly::LifePrices::of(
                s,
                t,
                player,
                out.classes.as_slice(),
            )));
        }
        if out.restricted {
            for (i, c) in out.classes.iter().enumerate() {
                if c.has_rider() && i < 32 {
                    out.rider_classes |= 1 << i;
                }
            }
        }
        for (i, &(_, _, rider)) in out.remembered.iter().enumerate() {
            if rider {
                out.rider_remembered |= 1 << i;
            }
        }
        if scan.rich_mana {
            // After the permanents, which a manual payment then lists before it.
            if t.can(Capability::LifeOrUnlimitedMana) {
                super::rich::paid_life::collect_paid_life(s, t, player, paying, &mut out.extras)?;
            }
            for a in out.extras.iter().flat_map(|e| &e.activations) {
                out.has_consumed |= a.consumed;
                out.has_untap |= a.untaps;
            }
            if out.extras.iter().any(|e| !e.toll().is_none()) {
                out.price_life(s, t, player, paying);
            }
            super::rich::order_exhausts(&mut out);
            if scan.firsts.is_live() {
                super::rich::order_firsts(&mut out);
            }
        }
        if let Some(watched) = watched {
            out.watch(s, player, watched, paying);
        }
        if out.memory {
            out.note_colored(s, t, player);
        }
        Ok(out)
    }

    /// Whether a class is restricted, a source has twin classes or the pool holds mana that
    /// remembers the payment accepts: never in a game whose cards make no restricted mana and
    /// have no [`sacrifice_alternative`] or [`amount_alternatives`].
    #[inline]
    pub(super) fn has_memory(&self) -> bool {
        self.memory
    }

    /// Whether a source's mana abilities make two amounts ([`CLASS_ALTERNATIVE`]).
    #[inline]
    pub(super) fn has_alternatives(&self) -> bool {
        self.classes().iter().any(Class::is_alternative)
    }

    /// Whether a class is restricted or the pool holds mana that remembers the payment
    /// accepts: [`Sources::has_memory`] less the twins, whose taps a plan's search counts
    /// together but whose mana pays as any other source's does.
    #[inline]
    pub(super) fn remembers(&self) -> bool {
        self.restricted || !self.remembered.is_empty()
    }

    #[inline]
    pub(super) fn has_several(&self) -> bool {
        self.has_several
    }

    /// The mana that remembers in the pool that the payment accepts
    /// ([`Sources::remembered`]).
    pub(super) fn remembered(&self) -> &[(u8, u8, bool)] {
        self.remembered.as_slice()
    }

    /// The floating remainder, sources sacrificed, remembered mana spent, how often the spell
    /// gets a rider, for a spell that reads them, the colors spent, and what costly sources
    /// cost ([`Sources::price`]). Plans of one outcome are one choice (§10).
    #[inline]
    #[allow(clippy::type_complexity)]
    pub(super) fn outcome(
        &self,
        p: PlanRef<'_, L>,
    ) -> ([L::Mana; KINDS], u16, RememberedSet, u64, u8, (bool, u16)) {
        (
            p.left,
            self.sacrificed(p),
            p.remembered,
            self.rides(p),
            p.colors,
            self.price(p),
        )
    }

    pub(super) fn classes(&self) -> &[Class<L>] {
        self.classes.as_slice()
    }

    /// The amount to activate for, where the source of class `ci` makes two.
    pub(super) fn amount_to_activate(&self, ci: usize) -> Option<u8> {
        let (all, c) = (self.classes(), &self.classes()[ci]);
        let other = c.twin().map(|tw| &all[usize::from(tw)]);
        (c.is_alternative() || other.is_some_and(Class::is_alternative)).then_some(c.amount)
    }

    /// How many sources a plan sacrifices, including in a rich sequence.
    #[inline]
    pub(super) fn sacrificed(&self, plan: PlanRef<'_, L>) -> u16 {
        if !self.has_consumed {
            return 0;
        }
        let class_total: u16 = self
            .classes()
            .iter()
            .zip(plan.taps.iter())
            .filter_map(|(c, &n)| c.is_consumed().then_some(u16::from(n)))
            .sum();
        class_total + plan.sequence.map_or(0, |seq| seq.sacrificed(&self.extras))
    }

    /// Whether `plan` untaps a permanent (`{Q}`, see CR 107.6), which can invalidate a tapped cost.
    #[inline]
    pub(super) fn untaps(&self, plan: PlanRef<'_, L>) -> bool {
        self.has_untap && plan.sequence.is_some_and(|seq| seq.untaps(&self.extras))
    }

    /// Whether paying by `plan` only taps permanents and spends mana: no rich sequence, and
    /// no source it sacrifices, exiles from the hand or pays life for ([`Class::is_costly`]).
    pub(crate) fn only_taps(&self, plan: PlanRef<'_, L>) -> bool {
        plan.sequence.is_none()
            && (self.classes().iter().zip(plan.taps.iter()))
                .all(|(c, &n)| n == 0 || c.flags & CHANGES == 0)
    }

    /// The taps of `plan` beyond tapping permanents for mana alone: of each class that
    /// sacrifices, exiles from the hand or pays life for its sources ([`CHANGES`]), and of
    /// each class that shares its members with another ([`Class::twin`]), since which member
    /// such a class takes can depend on its twin's taps. None for a plan with a rich sequence.
    fn changes(&self, plan: PlanRef<'_, L>) -> Option<Taps<L>> {
        if plan.sequence.is_some() {
            return None;
        }
        let mut taps = plan.taps.clone();
        for (i, c) in self.classes().iter().enumerate() {
            if c.flags & CHANGES == 0 && c.twin == NO_TWIN {
                taps[i] = 0;
            }
        }
        Some(taps)
    }

    /// Adds to `tapped` one tap of the source in `slot`, in the class that counts its taps: the
    /// one class that holds it and is no twin ([`Class::is_twin`]), or of a stack split into
    /// several classes ([`CLASS_SPLIT`]), the first with a source left.
    pub(super) fn tap_one(&self, tapped: &mut Taps<L>, slot: L::Slot) {
        for (i, c) in self.classes().iter().enumerate() {
            if c.members.contains(slot)
                && !c.is_twin()
                && (!L::Multiplicity::SUPPORTED
                    || c.flags & CLASS_SPLIT == 0
                    || tapped[i] < c.count)
            {
                tapped[i] += 1;
                return;
            }
        }
    }

    /// Whether the source in `slot` is tapped by a plan.
    pub(super) fn taps_slot(&self, tapped: &Taps<L>, slot: L::Slot) -> bool {
        self.classes()
            .iter()
            .zip(tapped.iter())
            .any(|(c, &taps)| c.members.contains(slot) && taps > 0)
    }
}
