//! The instructions that exile cards face down, or put or turn permanents face down
//! ([`FaceDownEffect`]).
//!
//! Implements: none. The modules of face-down permanents and of exile implement their rules.

use vellum_card::{FaceDownEffect, FaceDownWay, Objects, Players};

use super::noted_card;
use crate::card::Stop;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::objects::linked;
use crate::replacement::event::Reason;
use crate::zones;

/// Carries out one [`FaceDownEffect`].
pub(super) fn face_down<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: FaceDownEffect,
) -> Result<Outcome<L>, Stop> {
    match effect {
        FaceDownEffect::ExileFaceDown(objects) => Ok(exile_face_down(run, objects)?),
        FaceDownEffect::ExileFaceDownLinked(objects) => Ok(exile_face_down_linked(run, objects)?),
        FaceDownEffect::ExileFaceDownSeenBy { cards, viewer } => {
            Ok(exile_face_down_seen_by(run, cards, viewer, false)?)
        }
        FaceDownEffect::ExileFaceDownLinkedSeenBy { cards, viewer } => {
            Ok(exile_face_down_seen_by(run, cards, viewer, true)?)
        }
        FaceDownEffect::CloakShuffled(objects) => {
            crate::actions::cloak_pile::instruction(run, objects, FaceDownWay::Cloak, false)
        }
        FaceDownEffect::CloakShuffledTapped(objects) => {
            crate::actions::cloak_pile::instruction(run, objects, FaceDownWay::Cloak, true)
        }
        FaceDownEffect::ManifestShuffled(objects) => {
            crate::actions::cloak_pile::instruction(run, objects, FaceDownWay::Manifest, false)
        }
        FaceDownEffect::TurnFaceDownAs(objects, way) => Ok(crate::objects::turn_down::instruction(
            run,
            objects,
            way.face(),
        )?),
        FaceDownEffect::ReturnFaceDown(objects) => {
            crate::actions::return_face_down::instruction(run, objects)
        }
        FaceDownEffect::ReturnFaceDownUnder(objects, under) => {
            crate::actions::return_face_down::under(run, objects, under)
        }
        FaceDownEffect::ReturnFaceDownTappedAs(objects, under, way) => {
            crate::actions::return_face_down::under_tapped(run, objects, under, way)
        }
        FaceDownEffect::PutFaceDownWithNotedName { objects, way } => {
            noted_card::put_face_down(run, objects, way)
        }
        FaceDownEffect::MayCastCopyWithNotedName => noted_card::may_cast_copy(run),
        FaceDownEffect::ReturnFaceDownLand { cards, subtype } => {
            crate::actions::return_face_down::as_land(run, cards, subtype)
        }
    }
}

/// [`FaceDownEffect::ExileFaceDown`]: "Exile [objects] face down" (see CR 406.3). The outcome is
/// the cards that are in exile, as an exile's is.
fn exile_face_down<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let objects = run.to_exile(objects);
    if objects.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    run.remember(objects)?;
    let found = run.with_piles(objects);
    let taker = run.taker();
    zones::exile_face_down_by(run.game(), taker, objects, Reason::Exile)?;
    let outcome = run.now_exiled(found)?;
    // "Cards exiled this way" includes a card exiled face down.
    run.keep_exiled(outcome.objects);
    Ok(outcome)
}

/// [`FaceDownEffect::ExileFaceDownLinked`]: [`exile_face_down`], with the cards linked to the
/// object whose ability it is ([`linked::link`], see CR 607.2a). An ability with no source links
/// them to nothing.
fn exile_face_down_linked<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let source = run.resolution().source();
    let outcome = exile_face_down(run, objects)?;
    if let Some(source) = source {
        let by = run.resolution().text().0;
        linked::link_by(run.game(), outcome.objects, source, by)?;
    }
    Ok(outcome)
}

/// [`FaceDownEffect::ExileFaceDownSeenBy`]: [`exile_face_down`], after which each of `viewer` may
/// look at the cards while they stay exiled (see CR 406.3). With `linked`, they are also linked as
/// [`exile_face_down_linked`] says ([`FaceDownEffect::ExileFaceDownLinkedSeenBy`]).
fn exile_face_down_seen_by<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    viewer: Players,
    linked: bool,
) -> Result<Outcome<L>, Full> {
    let viewers = run.scene().players(viewer);
    let outcome = if linked {
        exile_face_down_linked(run, objects)?
    } else {
        exile_face_down(run, objects)?
    };
    let exiled = outcome.objects;
    run.game().state.allow_exile_look(exiled, viewers)?;
    for player in viewers.in_seat_order() {
        zones::look_at(run.game(), player, exiled);
    }
    Ok(outcome)
}
