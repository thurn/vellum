//! The faces a card can be played with as a land.
//!
//! Implements: CR 712.9

use vellum_card::definition::Shape;
use vellum_card::{FaceIx, Filter, Types, Words};
use vellum_kernel::filter::Evaluate as _;

use crate::bitboard::Bitboard;
use crate::continuous::rule_change::plays_a_prohibited_name;
use crate::decision::{Candidates, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{RuleKind, State, Zone};
use crate::table::{Capability, GameTable};

/// The first face of a card that is a land, which is the face [`Opt::PlayLand`] plays it with.
/// Whoever plays a card with a further one chooses between them ([`land_faces`],
/// [CR 712.9](https://yawgatog.com/resources/magic-rules/#R7129)): "A player playing a modal
/// double-faced card ... as a land chooses one of its faces that's a land before putting it onto
/// the battlefield."
#[allow(
    clippy::disallowed_methods,
    reason = "reads each face the card may be played as a land with"
)]
pub(crate) fn land_face<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Option<FaceIx> {
    let def = s.card_def(t, slot)?;
    def.face_ixs().find(|&face| {
        def.face(face).types.intersects(Types::LAND)
            && (face == FaceIx::FRONT || def.shape == Shape::Modal)
    })
}

/// The face of the card in `slot` after its [`land_face`] that is a land too, if it has one.
#[allow(
    clippy::disallowed_methods,
    reason = "reads each face the card may be played as a land with"
)]
fn further_land_face<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Option<FaceIx> {
    if !t.can(Capability::TwoLandFaces) {
        return None;
    }
    let def = s.card_def(t, slot)?;
    let is_land = |face| def.face(face).types.intersects(Types::LAND);
    (def.shape == Shape::Modal && is_land(FaceIx::FRONT) && is_land(FaceIx::BACK))
        .then_some(FaceIx::BACK)
}

/// The faces of the card in `slot` that are lands: its [`land_face`], then a further one.
pub(super) fn land_faces<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> [Option<FaceIx>; 2] {
    [land_face(s, t, slot), further_land_face(s, t, slot)]
}

/// Whether each face of the card in `slot` that is a land has a name that `player` can't play lands
/// with ([`vellum_card::Governed::PlayLandsNamed`]), so that nothing lets them play it, or an effect
/// keeps that very card from being played ([`State::is_barred_from_play`]). Two tests
/// while no card of the game says either.
#[inline]
pub(crate) fn only_prohibited_names<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> bool {
    s.is_barred_from_play(slot)
        || !(t.rules_of(RuleKind::CantPlayLandsNamed)).is_empty()
            && (land_faces(s, t, slot).into_iter().flatten())
                .all(|face| plays_a_prohibited_name(s, t, player, slot, face))
}

/// Lists each way to play the cards in `slots` as lands, in a game with a card that has two land
/// faces: one for each land face that `player` may play now. Something lets them play each card as
/// a land already, with one face at least. Out of line: only a game with such a card comes here.
#[cold]
#[inline(never)]
pub(crate) fn offer<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slots: Bitboard<L::Slot>,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    Candidates::<L>::extend_options(out, slots, |out, slot| {
        let further = further_land_face(s, t, slot);
        if further.is_none() || may_play(s, t, player, slot, FaceIx::FRONT) {
            out.push(Opt::PlayLand(slot))?;
        }
        match further {
            Some(face) if may_play(s, t, player, slot, face) => {
                out.push(Opt::PlayLandFace { slot, face })
            }
            _ => Ok(()),
        }
    })
}

/// Lists each way to play the card in `slot` as a land: a resolving effect lets `player` do so,
/// whichever land face they choose, except one whose name they can't play lands with
/// ([`plays_a_prohibited_name`]).
pub(in crate::casting) fn offer_while_resolving<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let further = further_land_face(s, t, slot);
    if further.is_none() || !plays_a_prohibited_name(s, t, player, slot, FaceIx::FRONT) {
        out.push(Opt::PlayLand(slot))?;
    }
    match further {
        Some(face) if !plays_a_prohibited_name(s, t, player, slot, face) => {
            out.push(Opt::PlayLandFace { slot, face })
        }
        _ => Ok(()),
    }
}

/// Whether `player`, whom something lets play the card in `slot` as a land, may play it with its
/// face `face`. In a hand, the player's own or an opponent's, or in exile every land face may be played. A rule change may let them play
/// only some lands from a graveyard or a library ([`super::rule_lands`]) or none with the face's name
/// ([`plays_a_prohibited_name`]), and the permission a card
/// gives for itself is printed on one face ([`own_permission`]), while a permanent's permission and
/// one for the top of an opponent's library are for the card.
fn may_play<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> bool {
    if plays_a_prohibited_name(s, t, player, slot, face) {
        return false;
    }
    match s.object(slot).zone() {
        Zone::Graveyard => {
            super::rule_lands(s, t, player, Some(face)).contains(slot)
                || own_permission(s, t, player, slot, face).is_some()
                || (t.can(Capability::CastsFromGraveyard)
                    && crate::casting::graveyard::lands(s, t, player).contains(slot))
        }
        Zone::Library => {
            super::rule_lands(s, t, player, Some(face)).contains(slot)
                || super::library_top::lands(s, t, player, Some(face)).contains(slot)
                || crate::casting::their_library_lands(s, t, player).contains(slot)
                || super::permitted_lands(s, t, player).contains(slot)
        }
        Zone::Hand
        | Zone::Battlefield
        | Zone::Exile
        | Zone::Stack
        | Zone::Nowhere
        | Zone::Merged
        | Zone::Command
        | Zone::Outside
        | Zone::Ante => true,
    }
}

/// Whether a permission to play the lands that `lands` accepts covers the card in `slot` played
/// with its face `face`: the card's own characteristics where it is (see [CR 712.8a]), or, of the
/// back face of a modal double-faced card, that face's together with continuous effects that reach
/// the card's zone (see [CR 712.9], by analogy with [CR 601.3e] for spells: "Continuous effects
/// that would apply to that object once it has those characteristics are also considered.").
///
/// [CR 712.8a]: https://yawgatog.com/resources/magic-rules/#R7128a
/// [CR 712.9]: https://yawgatog.com/resources/magic-rules/#R7129
/// [CR 601.3e]: https://yawgatog.com/resources/magic-rules/#R6013e
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the land is played with"
)]
pub(crate) fn accepts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
    lands: Filter,
) -> bool {
    if face == FaceIx::FRONT {
        lands.matches(s, t, slot, player, &Words::NONE)
    } else {
        let face = s.copiable(slot).turned(t, face).face(t);
        super::super::card_stats::accepts(s, t, player, slot, lands, face, 0)
    }
}

/// Whether `lands` accepts the card in `slot` played with some land face of it ([`accepts`]).
pub(in crate::casting) fn any_face_accepted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    lands: Filter,
) -> bool {
    (land_faces(s, t, slot).into_iter().flatten())
        .any(|face| accepts(s, t, player, slot, face, lands))
}

/// The ability of the land face `face` of the card in `slot`, in a graveyard, that lets `player`
/// play it from there with that face now, if it has one.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the printed permission on the land face that would be played"
)]
pub(in crate::casting) fn own_permission<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> Option<&'static vellum_card::Ability> {
    if s.lost_abilities_in_graveyard(t, slot) {
        return None;
    }
    let face = s.copiable(slot).turned(t, face).face(t);
    face.abilities.iter().find(|ability| {
        ability.self_play_zone() == Some(Zone::Graveyard)
            && ability
                .condition()
                .is_none_or(|condition| crate::interpret::holds_for(s, t, slot, player, condition))
    })
}
