//! Casts offered only in a keyword's own window: sneak's, during its caster's declare blockers
//! step, when its spell could not be cast otherwise.
//!
//! Implements: none. Sneak's window is `casting::keyed`'s (see CR 702.190a).

use crate::bitboard::Bitboard;
use crate::card::{Face, FaceIx};
use crate::decision::{OPTIONS, Opt, Refusal};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{State, TurnStep};
use crate::table::{Capability, GameTable};

use super::super::costs::{From, window_sets};
use super::super::keyed::window_open;
use super::copies::castable_def;
use super::refusal::refused_apart;
use super::{Situation, Ways, given_conspire};

/// Whether a priority decision of `player` may offer a sneak cast: a game with a sneak card,
/// in the player's own declare blockers step. Inline, as every priority decision asks it.
#[inline]
pub(super) fn open<L: Layout>(s: &State<L>, t: &GameTable, player: crate::ids::Seat) -> bool {
    t.can(Capability::SneakWindow)
        && s.turn().step() == TurnStep::DeclareBlockers
        && player == s.turn().active()
}

/// The cards among `cards` with a face that lists a cost only its window allows, if the window
/// is `open`, else none.
#[inline]
pub(super) fn cards<L: Layout>(
    open: bool,
    s: &State<L>,
    t: &GameTable,
    cards: Bitboard<L::Slot>,
    from: From,
) -> Bitboard<L::Slot> {
    if open {
        windowed(s, t, cards, from)
    } else {
        Bitboard::EMPTY
    }
}

/// [`cards`] in an open window.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the casting options each face of the card lists"
)]
fn windowed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    cards: Bitboard<L::Slot>,
    from: From,
) -> Bitboard<L::Slot> {
    cards.filter(|slot| {
        castable_def(s, t, slot, from).is_some_and(|def| {
            def.face_ixs().any(|f| {
                def.face(f).casting.iter().any(|option| {
                    (option.cost_keyword()).is_some_and(|keyword| keyword.window().is_some())
                })
            })
        })
    })
}

/// Appends the casts of `face` for a cost only its window allows, with any of its additional
/// costs. The window lifts the face's timing for those casts only.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn options<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    f: FaceIx,
    face: &'static Face,
    ways: Ways,
    in_own_hand: &dyn Fn() -> bool,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let player = now.player;
    if !window_open(s, t, player, face) {
        return Ok(());
    }
    let holds = |condition: &_| crate::interpret::holds_for(s, t, slot, player, condition);
    for costs in window_sets(face, in_own_hand, holds) {
        if ways.permitted(s, t, player, slot, face, costs)
            && refused_apart(
                s,
                t,
                now,
                slot,
                f,
                face,
                costs,
                From::Priority,
                ways.increase,
                true,
                &mut false,
            )
            .is_none()
        {
            let (from, increase) = (From::Priority, ways.increase);
            given_conspire::push(s, t, now, slot, f, costs, from, increase, out)?;
        }
    }
    Ok(())
}

/// Why `face` may not be cast now for a cost only its window allows, the furthest refusal
/// among those casts ([`super::keep_furthest`]), or `None` if one of them may be. What
/// [`options`] checks, for the card a player clicked.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn refusal<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    f: FaceIx,
    face: &'static Face,
    ways: Ways,
    in_own_hand: bool,
    prohibited: &mut bool,
) -> Option<Refusal<L>> {
    let player = now.player;
    let mut most = Some(Refusal::Timing { by: None });
    if !window_open(s, t, player, face) {
        return most;
    }
    let holds = |condition: &_| crate::interpret::holds_for(s, t, slot, player, condition);
    for costs in window_sets(face, || in_own_hand, holds) {
        if !ways.permitted(s, t, player, slot, face, costs) {
            continue;
        }
        let refused = refused_apart(
            s,
            t,
            now,
            slot,
            f,
            face,
            costs,
            From::Priority,
            ways.increase,
            true,
            prohibited,
        );
        // One cast that may be made is no refusal.
        super::keep_furthest(&mut most, refused?);
    }
    most
}
