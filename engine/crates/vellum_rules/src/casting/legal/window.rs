//! Casts offered only in a keyword's own window: sneak's, during its caster's declare blockers
//! step, when its spell could not be cast otherwise.
//!
//! Implements: none. Sneak's window is `casting::keyed`'s (see CR 702.190a).

use crate::bitboard::Bitboard;
use crate::card::{Castings, Face, FaceIx};
use crate::decision::{OPTIONS, Opt, Refusal};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{State, TurnStep};
use crate::table::{Capability, GameTable};

use super::super::costs::{From, option_sets, window_sets};
use super::super::graveyard;
use super::super::keyed::window_open;
use super::copies::castable_def;
use super::refusal::refused_apart;
use super::{Situation, Ways, given_conspire};

/// Whether a priority decision of `player` may offer a sneak cast: a game with a sneak card,
/// in the player's own declare blockers step. Inline, as every priority decision asks it.
#[inline]
pub(super) fn open<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    t.can(Capability::SneakWindow)
        && s.turn().step() == TurnStep::DeclareBlockers
        && player == s.turn().active()
}

/// The cards among `cards` with a face that lists a cost only its window allows, or to which a rule
/// change gives one in a graveyard, if the window is `open`, else none.
#[inline]
pub(super) fn cards<L: Layout>(
    open: bool,
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cards: Bitboard<L::Slot>,
    from: From,
) -> Bitboard<L::Slot> {
    if open {
        windowed(s, t, player, cards, from)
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
    player: Seat,
    cards: Bitboard<L::Slot>,
    from: From,
) -> Bitboard<L::Slot> {
    cards.filter(|slot| {
        castable_def(s, t, slot, from).is_some_and(|def| {
            def.face_ixs().any(|f| {
                let face = def.face(f);
                let printed = face.casting.iter().any(|option| {
                    (option.cost_keyword()).is_some_and(|keyword| keyword.window().is_some())
                });
                printed || !graveyard::keyed::numbers(s, t, player, slot, face).is_empty()
            })
        })
    })
}

/// The casts of `face` of the card in `slot` for a cost that only its window allows, each with the
/// generic mana a permission adds: those for a cost the face lists, where one of `ways` or a rule
/// change about the keyword ([`graveyard::keyed`]) lets the card be cast for it, and those for a cost
/// that such a rule change gives the card in a graveyard, with any of the face's additional costs and
/// none of its alternative ones (see [CR 118.9a]): "Only one alternative cost can be applied to any one
/// spell as it's being cast."
///
/// [CR 118.9a]: https://yawgatog.com/resources/magic-rules/#R1189a
fn casts<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: &'static Face,
    ways: Ways,
    in_own_hand: &dyn Fn() -> bool,
) -> Vec<(Castings, u8)> {
    let player = now.player;
    let holds = |condition: &_| crate::interpret::holds_for(s, t, slot, player, condition);
    let printed = window_sets(face, in_own_hand, holds).filter_map(|costs| {
        if graveyard::keyed::pays(s, t, player, slot, face, costs) {
            Some((costs, 0))
        } else {
            let plain = ways.plain && !ways.alternative;
            (plain && ways.permitted(s, t, player, slot, face, costs))
                .then_some((costs, ways.increase))
        }
    });
    let given = graveyard::keyed::numbers(s, t, player, slot, face);
    let given = given.into_iter().flat_map(|number| {
        option_sets::<false>(face, true, || false, |_| false)
            .map(move |costs| (costs.with_keyed(number), 0))
    });
    printed.chain(given).collect()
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
    for (costs, increase) in casts(s, t, now, slot, face, ways, in_own_hand) {
        let from = From::Priority;
        let refused = refused_apart(
            s, t, now, slot, f, face, costs, from, increase, true, &mut false,
        );
        if refused.is_none() {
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
    for (costs, increase) in casts(s, t, now, slot, face, ways, &|| in_own_hand) {
        let from = From::Priority;
        let refused = refused_apart(
            s, t, now, slot, f, face, costs, from, increase, true, prohibited,
        );
        // One cast that may be made is no refusal.
        super::keep_furthest(&mut most, refused?);
    }
    most
}
