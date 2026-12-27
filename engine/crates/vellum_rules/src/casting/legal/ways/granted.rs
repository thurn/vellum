//! The ways to cast a card from a graveyard that an effect grants it: escape, retrace and
//! mayhem. Granted flashback is a casting permission instead ([`flashback::granted_cost`]).
//!
//! Implements: none. Reads what effects grant for the casting permissions of its parent module.

use vellum_card::Castings;
use vellum_kernel::query::zone_characteristics::Reach;
use vellum_kernel::reference::Graveyard;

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
        Granted::Escape | Granted::Retrace | Granted::JumpStart => {
            reach(s, t, slot, granted).is_some()
        }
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
        ]
        .into_iter()
        .any(|granted| has(s, t, player, slot, granted))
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
    } else {
        return;
    };
    if let Some(reach) = reach(s, t, slot, granted) {
        let face = s.definition(reach.source).face(t);
        crate::coverage::hit(&face.abilities[usize::from(reach.ability)]);
    }
}
