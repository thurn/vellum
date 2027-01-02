//! The card types and subtypes, and a given freerunning, of the spell a card is or would be, where an effect may make them
//! differ from those on its face.
//!
//! Implements: none. Reads a spell's characteristics for a rule change's filter.

use vellum_card::{
    CastingOption, Castings, Colors, CostKeyword, Face, FaceIx, Governed, Supertypes, Types, Words,
};
use vellum_kernel::subtypes::GameSubtypes;

use super::{accepts_through, any_accepts};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::{Capability, GameTable};

/// What a filter reads of a spell in place of its face's types and colors.
#[derive(Clone, Copy)]
pub(crate) struct Spelled<'a> {
    pub(crate) t: &'a GameTable,
    pub(crate) types: Types,
    pub(crate) supertypes: Supertypes,
    pub(crate) subtypes: GameSubtypes,
    pub(crate) colors: Colors,
    /// Whether a rule change in force gives the spell freerunning, which its face may not print.
    pub(crate) given_freerunning: bool,
    /// Whether the spell is kicked (see CR 702.33d).
    pub(crate) kicked: bool,
    /// The spell's power, where the cost of a spell depends on it ([`Capability::PricesPower`]).
    pub(crate) power: Option<i64>,
    /// The spell's toughness, where its power is asked for.
    pub(crate) toughness: Option<i64>,
    /// Whether the caster owns the spell (see CR 108.3 and see CR 112.2): an object with no owner,
    /// as in a zone players share, counts as owned.
    pub(crate) owned_by_caster: bool,
}

/// Whether `costs`, the options a spell of `face` is or would be cast with, have it kicked (see
/// CR 702.33d).
fn is_kicked(t: &GameTable, face: &Face, costs: Castings) -> bool {
    costs.is_kicked(face, t.keyed_grants())
}

impl<'a> Spelled<'a> {
    /// The types of the spell `face` of the card in `slot`, which `player` casts or cast with the
    /// options `costs`. None where the face says it all: always in a game whose cards change no
    /// type off the battlefield and no cost of a kicked spell, one of some power, or one owned by
    /// someone else.
    #[inline]
    pub(crate) fn of<L: Layout>(
        s: &State<L>,
        t: &'a GameTable,
        player: Seat,
        slot: L::Slot,
        face: &Face,
        costs: Castings,
    ) -> Option<Self> {
        if t.can_either(
            Capability::OtherZoneCharacteristics,
            Capability::ReachesElsewhere,
        ) || t.can_either(Capability::PricesKicked, Capability::PricesPower)
            || t.can(Capability::PricesOwner)
        {
            changed(s, t, player, slot, face, costs)
        } else {
            None
        }
    }

    /// What the spell `face` of the card in `slot` would be, for a rule that stops `player`
    /// casting it (see [CR 601.3]): the face, then the effects that reach other zones, and who owns
    /// the card. None while there are no such effects and `player` owns it, where the face says it
    /// all.
    ///
    /// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
    #[inline]
    pub(super) fn proposed<L: Layout>(
        s: &State<L>,
        t: &'a GameTable,
        player: Seat,
        slot: L::Slot,
        face: &Face,
    ) -> Option<Self> {
        // "Spells you don't own": the card says who owns it, not its face.
        // A commander whose owner chose a color for it (see CR 903.4b) also differs from its face.
        (s.reaches_elsewhere()
            || s.defined_commander_color(t, slot).is_some()
            || s.object(slot).owner().is_some_and(|owner| owner != player))
            .then(|| reached(s, t, player, slot, face))
            .flatten()
    }

    /// [`Spelled::of`] for mana that may be spent only on some spells, which may ask whether the
    /// spell is kicked (see CR 702.33d). `multikicked` says that its caster has announced one or
    /// more payments of a multikicker cost, which `costs` has only once they are paid.
    pub(crate) fn paid_for<L: Layout>(
        s: &State<L>,
        t: &'a GameTable,
        player: Seat,
        slot: L::Slot,
        face: &Face,
        (costs, multikicked): (Castings, bool),
    ) -> Option<Self> {
        let kicked = is_kicked(t, face, costs)
            || (multikicked
                && (face.casting.iter())
                    .any(|option| matches!(option, CastingOption::Multikicker(_))));
        if !kicked {
            return Spelled::of(s, t, player, slot, face, costs);
        }
        let mut spelled = changed(s, t, player, slot, face, costs)?;
        spelled.kicked = true;
        Some(spelled)
    }
}

/// [`Spelled::of`] in a game where types may change. A spell's characteristics are those of its
/// face after the effects on the stack (see [CR 601.2a]): "It has all the characteristics of the
/// card (or the copy of a card) associated with it". A card not yet on the stack also has what
/// the permission it would be cast under says of the spell, so that what only such a spell can
/// pay for is offered.
///
/// [CR 601.2a]: https://yawgatog.com/resources/magic-rules/#R6012a
#[cold]
#[inline(never)]
fn changed<'a, L: Layout>(
    s: &State<L>,
    t: &'a GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> Option<Spelled<'a>> {
    let at = face_ix(s, t, slot, face)?;
    let so_far = s.spell_characteristics(t, slot, at);
    let pt = (t.can(Capability::PricesPower)).then(|| s.spell_power_toughness(t, player, slot, at));
    let mut spelled = Spelled {
        t,
        types: so_far.types,
        supertypes: so_far.supertypes,
        subtypes: so_far.subtypes,
        colors: so_far.colors,
        given_freerunning: false,
        kicked: t.can(Capability::PricesKicked) && is_kicked(t, face, costs),
        power: pt.map(|(power, _)| power),
        toughness: pt.map(|(_, toughness)| toughness),
        owned_by_caster: s.object(slot).owner().is_none_or(|owner| owner == player),
    };
    crate::casting::types_to_come(s, t, player, slot, at, costs, &mut spelled);
    spelled.given_freerunning = is_given_freerunning(s, t, player, face, &spelled);
    Some(spelled)
}

/// Which of the faces of the card in `slot` is `face`.
#[allow(
    clippy::disallowed_methods,
    reason = "finds which of the card's faces is the one being cast"
)]
fn face_ix<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, face: &Face) -> Option<FaceIx> {
    // A face-down spell has its own blank faces, to which an effect may add types too (see
    // CR 708.4).
    // A copy of a card that is cast is a token, which no card represents (see CR 707.12).
    let def = (s.card_def(t, slot)).unwrap_or_else(|| t.def(s.definition(slot).record(t).0));
    (def.face_ixs())
        .chain([FaceIx::DOWN, FaceIx::DOWN_WARD])
        .find(|&ix| std::ptr::eq(s.copiable(slot).turned(t, ix).face(t), face))
}

/// [`Spelled::proposed`] of a card the face doesn't say all of.
#[cold]
#[inline(never)]
fn reached<'a, L: Layout>(
    s: &State<L>,
    t: &'a GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> Option<Spelled<'a>> {
    let ix = face_ix(s, t, slot, face)?;
    let so_far = if face.types.intersects(vellum_card::Types::LAND) {
        s.face_characteristics(t, slot, ix)
    } else {
        s.spell_characteristics(t, slot, ix)
    };
    Some(Spelled {
        t,
        types: so_far.types,
        supertypes: so_far.supertypes,
        subtypes: so_far.subtypes,
        colors: so_far.colors,
        given_freerunning: false,
        kicked: false,
        power: None,
        toughness: None,
        owned_by_caster: s.object(slot).owner().is_none_or(|owner| owner == player),
    })
}

/// Whether a rule change in force gives freerunning to the spell of `face` that `player` casts,
/// whose types are `spelled`: "Assassin spells you cast have freerunning {B}{B}."
fn is_given_freerunning<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    face: &Face,
    spelled: &Spelled,
) -> bool {
    let in_force = (s.rules_for(player)).common(t.rules_of(RuleKind::KeyedCost));
    let gives = |id, words: &Words| {
        matches!(t.rule(id).what, Governed::KeyedCost { spells, keyword, .. }
            if keyword == CostKeyword::Freerunning
                && accepts_through(spells, face, Some(spelled), 0, words))
    };
    any_accepts(s, t, player, in_force, &gives)
}
