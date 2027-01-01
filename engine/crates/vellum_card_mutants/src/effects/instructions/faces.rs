//! Neighbouring values of instructions that turn a card or permanent to another face.

use vellum_card::OwnRecipient;
use vellum_card::{
    DamageInstruction, DoorChange, Effect, Objects, Recipients, TransformedAttached,
};

use super::super::super::operands::{
    counters, objects_in, objects_of, recipient_players, recipients, single_in,
};
use super::Kind;

/// A transform becomes a flip, and a flip or a turn face up a transform; a turn
/// face down becomes one face up; a meld exiles its source alone, which
/// melds nothing.
pub(super) fn turned(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    if let Effect::Transform(o) = *effect {
        add(Kind::EffectObjects, "flip".into(), Effect::Flip(o));
    } else if let Effect::Flip(o) = *effect {
        add(Kind::EffectObjects, "turn".into(), Effect::Transform(o));
    } else if let Effect::TurnFaceUp(o) = *effect {
        add(Kind::EffectObjects, "turn".into(), Effect::Transform(o));
        objects_of(o, Effect::TurnFaceUp, add);
    } else if let Effect::TurnFaceDown(o) = *effect {
        add(Kind::EffectObjects, "turn up".into(), Effect::TurnFaceUp(o));
        objects_of(o, Effect::TurnFaceDown, add);
    } else if let Effect::Meld(_) | Effect::MeldAttacking(_) = *effect {
        let exile = Effect::Exile(Objects::This);
        add(Kind::EffectObjects, "exile only this".into(), exile);
    }
}

/// Doors of other Rooms, or a door that can only be unlocked where it could be locked too, and the
/// reverse.
pub(super) fn doors(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::Doors { rooms, how } = *effect else {
        return;
    };
    let (name, other) = match how {
        DoorChange::Unlock => ("lock or unlock", DoorChange::LockOrUnlock),
        DoorChange::LockOrUnlock => ("unlock only", DoorChange::Unlock),
    };
    let changed = Effect::Doors { rooms, how: other };
    add(Kind::Keyword, name.to_owned(), changed);
    objects_of(rooms, |rooms| Effect::Doors { rooms, how }, add);
}

/// Returns other cards, or the same ones tapped or untapped, under their owners' control or the
/// control of another
/// player, or with other counters or none.
pub(super) fn return_transformed(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::ReturnTransformed {
        cards,
        tapped,
        under,
        counters: placed,
    } = *effect
    else {
        return;
    };
    let build = |cards, under, counters| Effect::ReturnTransformed {
        cards,
        tapped,
        under,
        counters,
    };
    let other = Effect::ReturnTransformed {
        cards,
        tapped: !tapped,
        under,
        counters: placed,
    };
    add(Kind::PutTapped, format!("tapped {}", !tapped), other);
    objects_of(cards, |cards| build(cards, under, placed), add);
    if let Some(controller) = under {
        add(
            Kind::PutController,
            "under owners".to_owned(),
            build(cards, None, placed),
        );
        for (name, changed) in single_in(controller, |p| build(cards, Some(p), placed)) {
            add(Kind::PutController, name, changed);
        }
    }
    if let Some((kind, n)) = placed {
        add(
            Kind::PlacedCounter,
            "no counter".to_owned(),
            build(cards, under, None),
        );
        for (name, kind) in counters(kind) {
            add(
                Kind::PlacedCounter,
                name,
                build(cards, under, Some((kind, n))),
            );
        }
    }
}

/// Returns other cards, under another player's control, or attached to another player or permanent,
/// or, where nothing says what it is attached to, to a host its controller chooses.
pub(super) fn return_attached(
    how: TransformedAttached,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let build = |cards, under, to| {
        Effect::ReturnTransformedAttached(TransformedAttached { cards, under, to })
    };
    let TransformedAttached { cards, under, to } = how;
    objects_of(cards, |cards| build(cards, under, to), add);
    for (name, changed) in single_in(under, |p| build(cards, p, to)) {
        add(Kind::PutController, name, changed);
    }
    for (name, to) in recipient_players(to, recipients) {
        add(Kind::EffectPlayers, name, build(cards, under, to));
    }
    if let Recipients::Permanents(host) = to {
        let hosts = objects_in(host, &|o| build(cards, under, Recipients::Permanents(o)));
        for (name, host) in hosts {
            let changed = build(cards, under, Recipients::Permanents(host));
            add(Kind::EffectObjects, name, changed);
        }
    }
    add(
        Kind::EffectPlayers,
        "a chosen host".to_owned(),
        Effect::ReturnTransformed {
            cards,
            tapped: false,
            under: Some(under),
            counters: None,
        },
    );
}

/// The neighbours of becoming blocked, returning flipped and each source dealing damage to its
/// own recipient: other objects, another amount or recipient, and a return that does not flip.
pub(super) fn named(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    match *effect {
        Effect::BecomeBlocked(o) => objects_of(o, Effect::BecomeBlocked, add),
        Effect::ReturnFlipped(o) => {
            add(
                Kind::Keyword,
                "unflipped".to_owned(),
                Effect::ReturnToBattlefield(o),
            );
            objects_of(o, Effect::ReturnFlipped, add);
        }
        Effect::Damage(DamageInstruction::DealDamageByEach(from, to, amount)) => {
            let other = match to {
                OwnRecipient::Controller => OwnRecipient::Host,
                OwnRecipient::Host => OwnRecipient::Controller,
            };
            add(
                Kind::Keyword,
                "other recipient".to_owned(),
                Effect::Damage(DamageInstruction::DealDamageByEach(from, other, amount)),
            );
            let more = amount.saturating_add(1);
            add(
                Kind::Amount,
                format!("{more} damage"),
                Effect::Damage(DamageInstruction::DealDamageByEach(from, to, more)),
            );
            objects_of(
                from,
                |from| Effect::Damage(DamageInstruction::DealDamageByEach(from, to, amount)),
                add,
            );
        }
        _ => {}
    }
}
