//! Turning a permanent on the battlefield face down, by an instruction
//! ([`vellum_card::Effect::TurnFaceDown`]) or as another permanent enters
//! ([`vellum_card::Rewrite::Also`]).
//!
//! Implements: CR 708.2b, CR 712.13, CR 731.2f, CR 731.2j

use vellum_card::definition::Shape;
use vellum_card::{FaceIx, Objects};

use crate::bitboard::Bitboard;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{self, Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;

/// Whether an effect that turns the permanent in `slot` face down would do so. It must be face
/// up ([CR 708.2b]): "A face-down permanent can’t be turned face down." It must not be
/// double-faced ([CR 712.13]): "Double-faced permanents can’t be turned face down. If a spell or
/// ability tries to turn a double-faced permanent face down, nothing happens". What it copies
/// doesn't matter, only the card or token it is. The same holds of the cards of a merged
/// permanent ([CR 731.2j]): "A face-up merged permanent that contains a double-faced component
/// can’t be turned face down."
///
/// [CR 708.2b]: https://yawgatog.com/resources/magic-rules/#R7082b
/// [CR 712.13]: https://yawgatog.com/resources/magic-rules/#R71213
/// [CR 731.2j]: https://yawgatog.com/resources/magic-rules/#R7312j
pub(crate) fn can_turn_down<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let double_faced = |card: L::Card| {
        let shape = t.def(card).shape;
        shape.is_double_faced() || matches!(shape, Shape::Meld { .. })
    };
    !s.object(slot).face().is_face_down()
        && !double_faced(s.card_really_is(slot))
        // A permanent that only has the text of a double-faced card is none.
        && !(s.copiable(slot).merged_faces(t))
            .any(|(card, _)| double_faced(card))
}

/// Turns each of `named` that can be turned face down to the face-down face `face`, in the order their new timestamps take
/// (see CR 613.7m), and returns those. Every card of a merged permanent is turned with it
/// ([CR 731.2f]): "If a merged permanent is turned face down, each face-up component that
/// represents it is turned face down."
///
/// [CR 731.2f]: https://yawgatog.com/resources/magic-rules/#R7312f
fn turn_down<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    named: Bitboard<L::Slot>,
    face: FaceIx,
) -> Result<Bitboard<L::Slot>, Full> {
    let mut turned = Bitboard::EMPTY;
    for &slot in s.in_game_order(t, named)?.iter() {
        if let Some(permanent) = s.permanent_at(slot)
            && can_turn_down(s, t, slot)
        {
            s.turn_face_down(permanent, face)?;
            turned.insert(slot);
        }
    }
    if !turned.is_empty() {
        layers::refresh(s, t, sink)?;
        crate::game::designations::check_permanents(s, t, sink)?;
    }
    Ok(turned)
}

/// [`vellum_card::Effect::TurnFaceDown`]: "turn [permanents] face down", and
/// [`vellum_card::FaceDownEffect::TurnFaceDownAs`], whose effect lists the characteristics of
/// `face`. The outcome is the permanents turned.
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    face: FaceIx,
) -> Result<Outcome<L>, Full> {
    let named = run.permanents(objects).slots();
    let game = run.game();
    let turned = turn_down(game.state, game.table, game.sink, named, face)?;
    Ok(Outcome::acted_on(run.state(), turned))
}

/// "As this creature enters, turn [objects] face down", of the object in `slot`, which `player`
/// will control. It is not on the battlefield yet, and neither is anything entering with it, so
/// those enter face up. What it turns down is face down before it enters, and doesn't see it
/// enter.
#[cold]
#[inline(never)]
pub(crate) fn as_enters<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    objects: Objects,
) -> Result<(), Full> {
    let named = interpret::objects_for(s, t, slot, player, objects);
    turn_down(s, t, sink, named, FaceIx::DOWN)?;
    Ok(())
}
