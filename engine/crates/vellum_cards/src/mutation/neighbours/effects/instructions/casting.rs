//! Neighbouring values of an offer or a permission to cast a card during a resolution.

use vellum_card::{CastFace, Duration, Effect};

use super::super::super::operands::objects_in;
use super::Kind;

/// A permission for other cards. One that lasts until the end of the next turn also lasts
/// until the end of this one instead, which shows in the next turn, or until the next end step,
/// which shows in that end step. A permission cannot last "until your next turn".
pub(super) fn permit_cast(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::PermitCast {
        player,
        cards,
        duration,
        terms,
    } = *effect
    else {
        return;
    };
    let permit = |cards, duration| Effect::PermitCast {
        player,
        cards,
        duration,
        terms,
    };
    for (name, cards) in objects_in(cards, &|cards| permit(cards, duration)) {
        add(Kind::EffectObjects, name, permit(cards, duration));
    }
    if duration == Duration::EndOfYourNextTurn {
        for other in [Duration::EndOfTurn, Duration::UntilYourNextEndStep] {
            add(
                Kind::ModifyDuration,
                format!("lasting {other:?}"),
                permit(cards, other),
            );
        }
    }
}

/// A free cast becomes one that pays, and one that pays a free one. An offer that casts face
/// down or is limited by the mana spent on X also casts face up, and flips that limit.
pub(super) fn may_cast(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::MayCast {
        player,
        card,
        free,
        free_below,
        copy,
        face,
        within_x,
    } = *effect
    else {
        return;
    };
    let offer = |free, free_below, face, within_x| Effect::MayCast {
        player,
        card,
        free,
        free_below,
        copy,
        face,
        within_x,
    };
    add(
        Kind::FreeCast,
        format!("free: {}", !free),
        offer(!free, None, face, within_x),
    );
    if face != CastFace::Up || within_x {
        let up = offer(free, free_below, CastFace::Up, within_x);
        add(Kind::FreeCast, "face: Up".to_owned(), up);
        let limit = offer(free, free_below, face, !within_x);
        add(Kind::FreeCast, format!("within_x: {}", !within_x), limit);
    }
}
