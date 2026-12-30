//! The ways to cast a card from a graveyard that an effect grants it: escape, retrace, mayhem,
//! jump-start, beam me up and flashback for a cost with colored mana. Flashback for another cost is
//! a casting permission instead ([`flashback::granted_cost`]).
//!
//! Implements: none. Reads what effects grant for the casting permissions of its parent module.

use vellum_card::{Castings, Face};
use vellum_kernel::query::zone_characteristics::Reach;
use vellum_kernel::reference::Graveyard;

use super::super::super::costs::option_sets;
use crate::bitboard::Bitboard;
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::keywords::flashback;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// An ability an effect grants a card in a graveyard that lets it be cast from there.
#[derive(Clone, Copy)]
pub(super) enum Granted {
    Escape,
    Retrace,
    Mayhem,
    JumpStart,
    BeamMeUp,
}

/// The effect that gives the card in `slot` the ability `granted` now, if it is in a graveyard
/// and one does.
fn reach<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    granted: Granted,
) -> Option<Reach<L>> {
    let card = s.card_in(s.object_ref(slot), Graveyard)?;
    match granted {
        Granted::Escape => s.escape_from(t, card),
        Granted::Retrace => s.retrace_from(t, card),
        Granted::Mayhem => s.mayhem_from(t, card),
        Granted::JumpStart => s.jump_start_from(t, card),
        Granted::BeamMeUp => s.beam_me_up_from(t, slot).map(|given| given.reach),
    }
}

/// Whether an effect gives the card in `slot` escape or retrace in its graveyard now, or
/// mayhem that `player` may use ([`mayhem_is_open`]).
pub(super) fn has<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    granted: Granted,
) -> bool {
    match granted {
        Granted::Escape | Granted::Retrace => reach(s, t, slot, granted).is_some(),
        Granted::JumpStart => {
            reach(s, t, slot, granted).is_some() || s.has_resolved_jump_start(t, slot)
        }
        Granted::BeamMeUp => beam_me_up(s, t, slot).is_some(),
        Granted::Mayhem => {
            t.can(Capability::Mayhem)
                && mayhem_is_open(s, t, player, slot)
                && reach(s, t, slot, granted).is_some()
        }
    }
}

/// Whether `player` could cast the card in `slot` for a mayhem cost equal to its mana cost:
/// they discarded it this turn (see CR 702.187b), and it has a mana cost (see [CR 118.6]):
/// "Some objects have no mana cost. This represents an unpayable cost."
///
/// [CR 118.6]: https://yawgatog.com/resources/magic-rules/#R1186
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the mana cost of each face the card may be cast as"
)]
fn mayhem_is_open<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, slot: L::Slot) -> bool {
    s.discarded_this_turn_by(slot) == Some(player)
        && s.card_def(t, slot).is_some_and(|def| {
            (def.face_ixs().map(|f| def.face(f))).any(|face| face.playable() && face.has_mana_cost)
        })
}

/// The number among the game's keyed grants of the beam me up that an effect gives the card in
/// `slot` in its graveyard, where a spell of it could be cast for that: one of its faces is an
/// instant or a sorcery (see CR 702.196a), and has a mana cost to pay (see CR 118.6).
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the types and mana cost of each face the card may be cast as"
)]
pub(super) fn beam_me_up<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Option<u8> {
    let mut numbers = t.keyed_grants().beam_me_up().peekable();
    numbers.peek()?;
    s.card_in(s.object_ref(slot), Graveyard)?;
    let def = s.card_def(t, slot)?;
    if !(def.face_ixs().map(|f| def.face(f))).any(beams) {
        return None;
    }
    let given = s.beam_me_up_from(t, slot)?;
    numbers
        .find_map(|(number, not_granter)| (not_granter == given.exclude_source).then_some(number))
}

/// The number of the keyed grant that is the escape a resolved effect gives the card in `slot`
/// now, if one does.
#[cold]
#[inline(never)]
pub(super) fn resolved_escape<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Option<u8> {
    let mut numbers = t.keyed_grants().escapes().peekable();
    numbers.peek()?;
    let exiles = s.resolved_escape(t, slot)?;
    s.card_in(s.object_ref(slot), Graveyard)?;
    numbers.find_map(|(number, n)| (n == exiles).then_some(number))
}

/// Whether a card may be cast as `face` for a beam me up cost equal to its mana cost.
pub(super) fn beams(face: &Face) -> bool {
    face.playable() && face.is_instant_or_sorcery() && face.has_mana_cost
}

/// The casts of `face` for each of the flashback costs with colored mana that effects give its card,
/// `numbers` ([`flashback::numbers`]), with any of its additional costs.
pub(super) fn flashback_sets(face: &Face, numbers: u8) -> impl Iterator<Item = Castings> + '_ {
    (0..8)
        .filter(move |number| numbers & (1 << number) != 0)
        .flat_map(move |number| {
            option_sets::<false>(face, true, || false, |_| false)
                .map(move |costs| costs.with_keyed(number))
        })
}

/// The cards in `player`'s graveyard that an effect gives escape, retrace or flashback, or
/// mayhem they may use.
#[cold]
#[inline(never)]
pub(super) fn sources<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    rule_change::graveyard_to_play(s, t, player).filter(|slot| {
        [
            Granted::Escape,
            Granted::Retrace,
            Granted::Mayhem,
            Granted::JumpStart,
            Granted::BeamMeUp,
        ]
        .into_iter()
        .any(|granted| has(s, t, player, slot, granted))
            || resolved_escape(s, t, slot).is_some()
            || flashback::granted_cost(s, t, player, slot).is_some()
    })
}

/// Notes that the static ability that gives the card in `slot` the way it is cast with did what
/// it says, as the card is cast for `costs` ([`crate::coverage`]).
#[allow(
    clippy::disallowed_methods,
    reason = "marks the granting ability covered, by its place on the granting permanent's face"
)]
pub(in crate::casting) fn hit_granted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    costs: Castings,
) {
    let granted = if costs.escapes() {
        Granted::Escape
    } else if costs.retraces() {
        Granted::Retrace
    } else if costs.has_granted_mayhem() {
        Granted::Mayhem
    } else if costs.pays_granted_jump_start(t.keyed_grants()) {
        Granted::JumpStart
    } else if costs.pays_granted_beam_me_up(t.keyed_grants()) {
        Granted::BeamMeUp
    } else {
        return;
    };
    if let Some(reach) = reach(s, t, slot, granted) {
        let face = s.definition(reach.source).face(t);
        crate::coverage::hit(&face.abilities[usize::from(reach.ability)]);
    }
}
