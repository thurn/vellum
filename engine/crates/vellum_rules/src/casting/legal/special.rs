//! Legal casts that choose characteristics beyond the printed faces.
//!
//! Implements: CR 702.37a, CR 702.168a

use crate::bitboard::Bitboard;
use crate::card::{CardDef, Castings, FACE_DOWN, Face, FaceIx};
use crate::decision::{Candidates, OPTIONS, Opt};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{State, Zone};
use crate::table::{Capability, GameTable};

use super::ways::{Ways, can_fuse};
use super::{From, Situation, given_conspire, refused};

/// Whether the card could be cast fused or face down at this time. Keep these checks out
/// of the scan of potential spells in a game that has neither keyword.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "morph is printed on the front face and fuse on the combined face"
)]
pub(super) fn in_time<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    def: &CardDef,
    from: From,
) -> bool {
    (t.can(Capability::Morph)
        && face_down_face(def.front()).is_some()
        && super::in_time(s, t, now, slot, &FACE_DOWN, from))
        || (can_fuse(s, def, now.player, slot)
            && super::in_time(s, t, now, slot, def.face(FaceIx::FUSED), from))
}

/// Offers the available casts with combined or face-down characteristics. Only games
/// whose cards have fuse or morph visit this path.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn options<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    def: &CardDef,
    ways: Ways,
    from: From,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    for (face, costs) in casts(s, t, now.player, slot, def, ways) {
        if refused(s, t, now, slot, face, costs, from, ways.increase).is_none() {
            given_conspire::push(s, t, now, slot, face, costs, from, ways.increase, out)?;
        }
    }
    Ok(())
}

/// Appends the casts face down of each of `cards` that an effect offers during a resolution
/// ([`crate::card::CastFace::DownTurnedUpWhenUsed`]): as a 2/2 creature spell, whatever the
/// card is, with "no text, no name, no subtypes, and no mana cost" (see [CR 708.2a]).
///
/// [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
#[cold]
#[inline(never)]
pub(in crate::casting) fn face_down_casts<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    cards: Bitboard<L::Slot>,
    from: From,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    Candidates::<L>::extend_options(out, collapse(s, cards), |out, slot| {
        if s.card_def(t, slot).is_some()
            && refused(s, t, now, slot, FaceIx::DOWN, Castings::NONE, from, 0).is_none()
        {
            // A face-down spell is a creature spell, which may be given a keyword to pay for.
            given_conspire::push(s, t, now, slot, FaceIx::DOWN, Castings::NONE, from, 0, out)?;
        }
        Ok(())
    })
}

/// The face and casting options of each cast with combined or face-down characteristics that
/// `ways` let `player` try for the card in `slot`: face down for morph, then both halves for
/// fuse. Each is still to pass the checks of an ordinary cast.
#[allow(
    clippy::disallowed_methods,
    reason = "morph is printed on the front face"
)]
pub(super) fn casts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    def: &CardDef,
    ways: Ways,
) -> impl Iterator<Item = (FaceIx, Castings)> {
    let down = face_down_face(def.front());
    let morph = t.can(Capability::Morph)
        && ways.plain
        && !ways.alternative
        && down.is_some()
        // A card that may be cast only for life has no other alternative cost (see CR 118.9a).
        && !(t.can(Capability::CastsExiled)
            && super::super::exiled::asks_life(s, t, player, slot))
        // The permission to cast it from the top of a library or from exile must accept the
        // face-down spell, a 2/2 creature with no name and no mana cost, whatever the card is (see
        // CR 708.4).
        && (!matches!(s.object(slot).zone(), Zone::Library | Zone::Exile)
            || down.is_some_and(|down| {
                ways.permitted(s, t, player, slot, def.face(down), Castings::NONE)
                    && ways.allows_face_down(s, t, player, slot, down)
            }));
    let fuse = can_fuse(s, def, player, slot);
    [
        (morph, down.unwrap_or(FaceIx::DOWN), Castings::NONE),
        (fuse, FaceIx::FUSED, Castings::FUSE),
    ]
    .into_iter()
    .filter_map(|(allowed, face, costs)| allowed.then_some((face, costs)))
    .chain(face_down_for_more(s, t, slot, def, ways, down))
}

/// The casts face down of the card in `slot`, on top of a library or in exile, for a cost beside the {3} of
/// morph that a permission asks for ([`super::ways::added`]).
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face-down face the card would be cast as"
)]
fn face_down_for_more<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    def: &CardDef,
    ways: Ways,
    down: Option<FaceIx>,
) -> impl Iterator<Item = (FaceIx, Castings)> {
    let mut found = [None; vellum_card::AddedGrant::MOST_WAYS as usize];
    if t.can(Capability::Morph)
        && matches!(s.object(slot).zone(), Zone::Library | Zone::Exile)
        && let Some(down) = down
    {
        let casts = ways.added.face_down(def.face(down), t.keyed_grants());
        for (place, costs) in found.iter_mut().zip(casts) {
            *place = Some((down, costs));
        }
    }
    found.into_iter().flatten()
}

/// Appends the casts transformed of each of `cards` that an effect offers during a resolution
/// ([`crate::card::CastFace::Transformed`]): with its back face up on the stack (see
/// [CR 712.8a]): "If a double-faced card or a copy of a double-faced card is cast as a spell
/// “transformed” or “converted,” it's put on the stack with its back face up." Only that face
/// is evaluated (see [CR 712.8c]): "Only the face that will be face up on the stack is
/// evaluated to determine if it can be cast." A card with no transforming back face offers
/// none.
///
/// [CR 712.8a]: https://yawgatog.com/resources/magic-rules/#R7128a
/// [CR 712.8c]: https://yawgatog.com/resources/magic-rules/#R7128c
#[cold]
#[inline(never)]
pub(in crate::casting) fn transformed_casts<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    cards: Bitboard<L::Slot>,
    from: From,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    Candidates::<L>::extend_options(out, collapse(s, cards), |out, slot| {
        if s.card_def(t, slot)
            .is_some_and(|def| matches!(def.shape, crate::card::CardShape::Transforming))
            && refused(s, t, now, slot, FaceIx::BACK, Castings::NONE, from, 0).is_none()
        {
            let costs = Castings::NONE;
            given_conspire::push(s, t, now, slot, FaceIx::BACK, costs, from, 0, out)?;
        }
        Ok(())
    })
}

/// The face a card with morph, megamorph or disguise is cast face down with, if it has one.
/// As [CR 702.37a] says, "Morph is a static ability that functions in any zone from which you
/// could play the card it’s on", and disguise is cast the same way ([CR 702.168a]): "You may
/// cast this card as a 2/2 face-down creature with ward {2}".
///
/// [CR 702.37a]: https://yawgatog.com/resources/magic-rules/#R70237a
/// [CR 702.168a]: https://yawgatog.com/resources/magic-rules/#R702168a
pub(super) fn face_down_face(face: &Face) -> Option<FaceIx> {
    face.casting
        .iter()
        .find_map(|o| o.face_down_cast().map(|(_, face)| face))
}
