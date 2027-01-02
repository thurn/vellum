//! Which mana abilities the solver can group into classes and which it must plan in sequence.
//!
//! Implements: none. Classifies the production of available mana abilities.

use crate::card::{AbilityIx, CostAction, Face, INTRINSIC_MANA, ManaSet, ObjectAbility};
use crate::continuous::ability_cost::is_raised;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{AbilityMask as _, Derived, State};
use crate::table::{
    Capability, FaceFacts, GameTable, ManaFace, has_other_ability, is_consumed, is_costly,
    is_simple,
};

use super::super::firsts::FirstPrices;
use super::super::remembered::{has_restricted, is_granted_restricted, may_have_restricted};
use super::super::{changes, rich};
use super::{Paying, allowed, can_tap};

/// The sequence search includes the permanent's restricted abilities. Only a source
/// assigned to classes can also supply a separate restricted class (see [CR 107.5]):
/// "A permanent that's already tapped can't be tapped again to pay the cost."
///
/// [CR 107.5]: https://yawgatog.com/resources/magic-rules/#R1075
pub(super) enum Production<S> {
    Sequence,
    Classes {
        plain: Option<(u8, u8, bool, bool)>,
        restricted: Option<RestrictedSlot<S>>,
    },
}

/// A candidate for a restricted class. It may share a tap with a plain class.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub(super) struct RestrictedSlot<S>(S);

impl<S> RestrictedSlot<S> {
    pub(super) fn slot(self) -> S {
        self.0
    }
}

pub(super) struct SourceScan<'a, L: Layout> {
    pub(super) s: &'a State<L>,
    pub(super) t: &'a GameTable,
    pub(super) player: Seat,
    pub(super) rich_mana: bool,
    pub(super) reads_restrictions: bool,
    /// The payment's discount of the first activated ability of an artifact this turn.
    pub(super) firsts: FirstPrices,
    pub(super) changes: Option<changes::ChangeScan<L>>,
}

impl<'a, L: Layout> SourceScan<'a, L> {
    pub(super) fn new(s: &'a State<L>, t: &'a GameTable, player: Seat, paying: Paying<L>) -> Self {
        let rich_mana = t.can_either(Capability::PricedMana, Capability::ManaChanges);
        Self {
            s,
            t,
            player,
            rich_mana,
            reads_restrictions: paying.reads_restrictions(t),
            firsts: if rich_mana {
                FirstPrices::of(s, t, player, paying)
            } else {
                FirstPrices::NONE
            },
            changes: (rich_mana && s.has_mana_changes())
                .then(|| changes::ChangeScan::new(paying.reads_restrictions(t).then_some(paying))),
        }
    }

    #[inline]
    pub(super) fn classify(&self, slot: L::Slot, d: &Derived<L>) -> Production<L::Slot> {
        let (s, t, player) = (self.s, self.t, self.player);
        let plain = source_unless_changed(s, t, player, slot, d, |mana| {
            self.changes.as_ref().is_some_and(|scan| {
                needs_change_scan(s, t, slot, d, mana) && scan.matches(s, t, slot)
            })
        });
        if self.rich_mana
            && ((plain.is_none() && may_have_rich_mana(s, t, slot, d)) || self.firsts.plans(d))
        {
            return Production::Sequence;
        }
        let restricted = self.reads_restrictions
            && may_have_restricted(s, t, slot)
            && can_tap(s, t, player, slot, d)
            && !(self.rich_mana && rich::has_extra_mana(s, t, slot));
        Production::Classes {
            plain,
            restricted: restricted.then_some(RestrictedSlot(slot)),
        }
    }
}

/// What a source `player` controls makes, if the permanent in `slot`, whose derived
/// characteristics are `d`, is one: the kinds of mana, how much, whether it has another
/// ability, and whether making it sacrifices the source.
#[inline]
pub(in crate::mana) fn source<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    d: &Derived<L>,
) -> Option<(u8, u8, bool, bool)> {
    source_unless_changed(s, t, player, slot, d, |mana| {
        s.has_mana_changes()
            && needs_change_scan(s, t, slot, d, mana)
            && changes::matches_any(s, t, slot)
    })
}

/// A threshold greater than one cannot affect printed single-mana abilities when the game
/// has no other way to change how much mana their tap produces.
#[inline]
pub(in crate::mana) fn needs_change_scan<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    d: &Derived<L>,
    facts: FaceFacts,
) -> bool {
    t.can(Capability::ManaChangesOne)
        || (d.types.intersects(vellum_card::Types::LAND)
            && (facts.taps_for_multiple() || !s.makes_card_mana_with(slot, d)))
}

/// Lets the payment's source scan reuse the changes it found when it collects rich activations.
#[allow(
    clippy::inline_always,
    reason = "shares the candidate checks with the source scan"
)]
#[inline(always)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads a permanent's face up, which the table's facts describe"
)]
pub(in crate::mana) fn source_unless_changed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    d: &Derived<L>,
    changes_mana: impl FnOnce(FaceFacts) -> bool,
) -> Option<(u8, u8, bool, bool)> {
    // Looked up only past the table's facts, which most permanents stop at.
    let face = || s.definition(slot).face(t);
    let facts = s.definition(slot).facts(t);
    let mana = facts.mana;
    // The table's facts stand in for reading the face, for a permanent that makes its card's
    // mana: they must say what reading it would. One that lost an ability, or whose land
    // types an effect changed, is read ability by ability (see CR 613.1f, see CR 305.7), as is a
    // merged permanent, which has the abilities of the cards under it too (see CR 702.140e).
    let card_mana = || s.makes_card_mana_with(slot, d);
    debug_assert!(
        mana != ManaFace::Not
            || !card_mana()
            || read_source(s, t, player, slot, face(), mana).is_none(),
        "a face the table calls no source makes mana"
    );
    if mana == ManaFace::Not && card_mana() {
        return None;
    }
    let without_tap = if can_tap(s, t, player, slot, d) {
        None
    } else if t.can(Capability::SacrificeAlternative) && d.controller == player {
        Some(sacrifice_without_tap(s, t, player, slot)?.1)
    } else {
        return None;
    };
    // A change that asks for no tap applies to a source that is sacrificed without one, too. One
    // call for both kinds of source, or the compiler puts this scan out of line.
    if changes_mana(facts) {
        return None;
    }
    if let Some(made) = without_tap {
        return Some((made.colors, made.amount, false, true));
    }
    if mana == ManaFace::Not
        && !t.can_either(Capability::PricedMana, Capability::ManaChanges)
        && !merged(s, t, slot)
        && let Some(kinds) = s.fixed_mana_granted(d)
    {
        let plain = Some((kinds, 1, has_other_ability(face()), false));
        debug_assert_eq!(plain, read_source(s, t, player, slot, face(), mana));
        return plain;
    }
    if let ManaFace::Plain {
        kinds,
        amount,
        other,
    } = mana
        && card_mana()
    {
        let plain = Some((kinds, amount, other, false));
        debug_assert_eq!(
            plain,
            read_source(s, t, player, slot, face(), mana),
            "a plain source's mana, as the table has it"
        );
        return plain;
    }
    // Past the plain faces, which most sources are: the rich path plans a priced face.
    if mana == ManaFace::Priced && card_mana() {
        return None;
    }
    if let Some(plain) = with_added_land_mana(s, t, player, slot, d, face, mana) {
        return Some(plain);
    }
    if s.any_abilities_lost() && { d.lost } == L::AbilityMask::ALL {
        return lost_every_ability(s, t, player, slot, face(), mana);
    }
    read_source(s, t, player, slot, face(), mana)
}

/// What [`read_source`] would find of a land whose mana differs from its card's only by the
/// mana abilities of basic land types an effect added, as every land under Yavimaya, Cradle
/// of Growth makes {G} too ([`State::added_land_mana`]): the table's facts with those kinds,
/// for a face that makes one mana at a time or none. `None` for any other permanent, which is
/// read ability by ability.
#[inline]
fn with_added_land_mana<'t, L: Layout>(
    s: &State<L>,
    t: &'t GameTable,
    player: Seat,
    slot: L::Slot,
    d: &Derived<L>,
    face: impl Fn() -> &'t Face,
    mana: ManaFace,
) -> Option<(u8, u8, bool, bool)> {
    // A static ability may make the added types' mana cost mana or life, which `read_source` asks.
    if t.can(Capability::ActivationTax) {
        return None;
    }
    let plain = match mana {
        ManaFace::Plain {
            kinds,
            amount: 1,
            other,
        } => (kinds | s.added_land_mana(slot, d)?, 1, other, false),
        // A face that makes no mana of its own makes only the added types' mana.
        ManaFace::Not => match s.added_land_mana(slot, d)? {
            0 => return None,
            added => (added, 1, has_other_ability(face()), false),
        },
        ManaFace::Plain { .. } | ManaFace::Read { .. } | ManaFace::Priced => return None,
    };
    debug_assert_eq!(
        Some(plain),
        read_source(s, t, player, slot, face(), mana),
        "a land's mana with its added basic land types'"
    );
    Some(plain)
}

/// [`read_source`] for a permanent that has lost every ability of its face, as a nonbasic
/// land under Blood Moon has. A land whose land types an effect set loses "all abilities
/// generated from its rules text" and gains "the appropriate mana ability for each new basic
/// land type" (see [CR 305.7]). In a game where no card grants or lends an ability, no object has
/// the abilities of another face and no mana ability is priced or changed, those intrinsic
/// mana abilities are all it has, so its mana is read without walking its face's abilities.
///
/// Out of line: only a game with an effect that removes every ability comes here.
///
/// [CR 305.7]: https://yawgatog.com/resources/magic-rules/#R3057
#[cold]
#[inline(never)]
fn lost_every_ability<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    facts: ManaFace,
) -> Option<(u8, u8, bool, bool)> {
    let kinds = s.intrinsic_mana(t, slot);
    if kinds == 0
        || t.can_either(Capability::Grants, Capability::OtherFaceAbilities)
        || t.can_either(Capability::GrantsMana, Capability::PricedMana)
        || t.can(Capability::ManaChanges)
    {
        return read_source(s, t, player, slot, face, facts);
    }
    // A merged permanent's other cards may have other abilities: it is a class of its own,
    // as `read_source` makes it.
    let other = facts.other().unwrap_or_else(|| has_other_ability(face)) || merged(s, t, slot);
    let intrinsic = Some((kinds, 1, other, false));
    debug_assert_eq!(intrinsic, read_source(s, t, player, slot, face, facts));
    intrinsic
}

/// Whether the permanent in `slot` is a merged permanent with the abilities of the cards
/// under it ([`ObjectAbility::Merged`]): never, after one test, in a game with no card that
/// merges.
#[inline]
fn merged<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    t.can(Capability::Merges) && s.has(t, slot, ObjectAbility::Merged(0, AbilityIx::new(0)))
}

/// Whether a card merged under the permanent in `slot`, or text it took in an exchange, prints a
/// restricted mana ability: never, after one test, in a game with no card that merges.
#[inline]
pub(in crate::mana) fn is_merged_restricted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> bool {
    t.can(Capability::Merges) && has_merged_restricted(s, t, slot)
}

#[cold]
#[inline(never)]
fn has_merged_restricted<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.merged_faces_now(t, slot)
        .any(|(card, face)| t.facts(card, face).has_restricted_mana())
}

/// Whether a card merged under the permanent in `slot`, or text it took in an exchange, prints a
/// costly mana ability: never, after one test, in a game with no card that merges.
#[inline]
pub(in crate::mana) fn is_merged_costly<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> bool {
    t.can(Capability::Merges) && has_merged_costly(s, t, slot)
}

#[cold]
#[inline(never)]
fn has_merged_costly<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.merged_faces_now(t, slot)
        .any(|(card, face)| t.facts(card, face).has_costly_mana())
}

/// Amount and whether the source is consumed by its mana activation, for payment previews.
#[must_use]
pub fn mana_contribution<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Option<(u8, bool)> {
    source(s, t, player, slot, s.derived(slot)).map(|(_, amount, _, consumed)| (amount, consumed))
}

/// The fixed production of a source that can sacrifice itself without tapping.
#[cold]
#[inline(never)]
pub(in crate::mana) fn sacrifice_without_tap<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Option<(ObjectAbility, ManaSet)> {
    if !super::may_be_sacrificed_for_mana(s, t, slot) {
        return None;
    }
    let (ability, a) = super::may_sacrifice_for_mana(s, t, slot).find(|&(ability, a)| {
        is_consumed(a)
            && !a.timing().needs_priority()
            && !a.cost().does(CostAction::Tap)
            && a.produces().colors != 0
            && !is_raised(s, t, player, slot, a)
            && allowed(s, t, slot, a, player, || s.ability_words(t, slot, ability))
    })?;
    Some((ability, a.produces()))
}

/// What [`source`] finds, read from the face of an untapped source `player` controls that may
/// tap for mana now, the permanent in `slot`: of the abilities it has
/// ([`State::abilities`]), with the intrinsic mana abilities of its basic land types
/// ([`State::intrinsic_mana`]), each of which makes one mana of its kind.
fn read_source<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    facts: ManaFace,
) -> Option<(u8, u8, bool, bool)> {
    if t.can_either(Capability::PricedMana, Capability::ManaChanges)
        && super::super::rich::has_rich_ability(s, t, slot)
    {
        return None;
    }
    let mut kinds = 0;
    let mut amount = 0;
    let conditional = each_made(s, t, player, slot, |k, n, _| {
        kinds |= k;
        if amount != 0 && amount != n {
            // Mana abilities of different amounts and, with an intrinsic one, different
            // kinds, as Ancient Tomb's {C}{C} under Yavimaya, Cradle of Growth's {G}: the
            // class says the smaller amount of the union of their kinds, which never says
            // that the source pays what it cannot (`capacity`'s rule for twins). It is a class
            // of its own, as a conditional source is, and `Sources::of` plans it as two
            // classes, one per amount ([`amount_alternatives`]).
            amount = amount.min(n);
            true
        } else {
            amount = n;
            false
        }
    });
    if kinds == 0 {
        // The source's available mana ability sacrifices it.
        let (_, a) = super::may_sacrifice_for_mana(s, t, slot).find(|&(ability, a)| {
            is_consumed(a)
                && !a.timing().needs_priority()
                && allowed(s, t, slot, a, player, || s.ability_words(t, slot, ability))
        })?;
        debug_assert!(
            a.produces().amount == 1 || a.produces().colors.is_power_of_two(),
            "a source of several mana makes one kind"
        );
        return Some((a.produces().colors, a.produces().amount, false, true));
    }
    debug_assert!(
        amount == 1 || kinds.is_power_of_two(),
        "a source of several mana makes one kind"
    );
    // A merged permanent's other cards may have other abilities: it is a class of its own.
    let face_other = facts.other().unwrap_or_else(|| has_other_ability(face));
    // So is one granted restricted mana, or granted an ability that sacrifices it for mana,
    // whose two ways to be tapped are twin classes.
    let other = face_other
        || merged(s, t, slot)
        || is_granted_restricted(s, t, slot)
        || super::is_granted_alternative(s, t, slot);
    Some((kinds, amount, conditional || other, false))
}

/// Calls `made` with the kinds and amount of each mana ability for {T} alone that the
/// permanent in `slot` has and `player` may activate now, and with whether the caller found
/// that mana to differ from the earlier abilities' in amount: first the intrinsic abilities
/// of its basic land types together, which make one mana each, then its simple mana
/// abilities ([`is_simple`]). Returns whether the source's mana depends on other permanents
/// or on `made`'s answers, which makes it a class of its own.
fn each_made<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    mut made: impl FnMut(u8, u8, &crate::card::Ability) -> bool,
) -> bool {
    let intrinsic = s.intrinsic_mana(t, slot);
    let mut conditional = false;
    if intrinsic != 0 {
        conditional |= made(intrinsic, 1, &INTRINSIC_MANA[lowest(intrinsic)]);
    }
    for (ability, a) in s.abilities(t, slot).filter(|(_, a)| is_simple(a)) {
        let words = || s.ability_words(t, slot, ability);
        // A source whose mana depends on other permanents, as Floodfarm Verge's {U}, is a
        // class of its own: tapping it rather than another making the same mana now can
        // leave different mana for later.
        if a.only_if_you_control().is_some() || a.condition().is_some() {
            conditional = true;
            if !allowed(s, t, slot, a, player, words) {
                continue;
            }
        }
        let produced = a.produces();
        let (k, n) = if produced == ManaSet::NONE && crate::table::has_dynamic_kinds(a) {
            conditional = true;
            let kinds = changes::dynamic_kinds(s, t, slot, a, &words());
            (kinds, u8::from(kinds != 0))
        } else {
            (produced.colors, produced.amount)
        };
        if n > 0 {
            conditional |= made(k, n, a);
        }
    }
    conditional
}

/// The index of the lowest kind of mana in `kinds`, which is not empty.
fn lowest(kinds: u8) -> usize {
    usize::try_from(kinds.trailing_zeros()).expect("a bit in a byte")
}

/// The two ways a source `player` controls makes mana, the permanent in `slot`, if its mana
/// abilities for {T} alone make two different amounts, as Ancient Tomb under Yavimaya,
/// Cradle of Growth taps for {G} with the intrinsic ability of a Forest or for {C}{C} with
/// its own: for the smaller amount and then the larger, the kinds of mana the abilities of
/// that amount make, how much, and whether one of them does more than add mana
/// ([`is_costly`]). Its controller chooses which mana ability to activate (see
/// [CR 605.3a]): "A player may activate an activated mana ability whenever they have
/// priority". `None` for a source of one amount, and for one of three or more amounts, which
/// [`source`]'s one class of the smallest amount of every kind stands for.
///
/// Out of line: only a source that may make two amounts comes here
/// (`sources::may_make_two_amounts`).
///
/// [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a
#[cold]
#[inline(never)]
pub(in crate::mana) fn amount_alternatives<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Option<[(u8, u8, bool); 2]> {
    let mut groups: [(u8, u8, bool); 2] = [(0, 0, false); 2];
    let mut more = false;
    each_made(s, t, player, slot, |k, n, a| {
        match groups.iter_mut().find(|g| g.1 == n || g.1 == 0) {
            Some(g) => *g = (g.0 | k, n, g.2 || is_costly(a)),
            None => more = true,
        }
        false
    });
    if more || groups[1].1 == 0 {
        return None;
    }
    vellum_kernel::sorting::by_key(&mut groups, |g| g.1);
    Some(groups)
}

/// A face without a mana ability needs the rich scan only if its current abilities may
/// differ from the face's, or if the face has a restricted ability.
/// The source scan already has the permanent's layer results in `d`.
#[expect(
    clippy::inline_always,
    reason = "the source scan can reuse its face facts and layer results for each permanent"
)]
#[inline(always)]
pub(in crate::mana) fn may_have_rich_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    d: &Derived<L>,
) -> bool {
    let facts = s.definition(slot).facts(t);
    facts.mana != ManaFace::Not
        || has_restricted(s, t, slot, facts)
        || t.can(Capability::GrantsMana)
        || !s.makes_card_mana_with(slot, d)
}
