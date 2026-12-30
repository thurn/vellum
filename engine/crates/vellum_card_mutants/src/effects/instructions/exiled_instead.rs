//! Neighbouring values of [`Effect::ExiledInstead`]: other objects, and the other departure. And
//! of [`Effect::ReplaceUntil`]: of other objects, another number, or for another time. And of
//! [`Effect::ReplaceNextDraw`]: of another player's draws, or for another time.

use vellum_card::{
    Departure, Duration, Effect, Filter, Objects, Players, Replaced, Replacement, Zone,
};

use super::super::super::targets::{Scope, filters_matching};
use super::super::super::{continuous, leak};
use super::super::accepted;
use super::{Kind, objects_of, players};

/// The neighbours of an [`Effect::ReplaceNextDraw`]: of each draw, also the next draw alone and
/// each draw for good.
pub(super) fn replaced_draws(
    player: Players,
    instead: &'static Effect,
    lasting: Option<Duration>,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let of = |player, lasting| Effect::ReplaceNextDraw {
        player,
        instead,
        lasting,
    };
    for (name, player) in players(player) {
        add(Kind::EffectPlayers, name, of(player, lasting));
    }
    if lasting.is_some() {
        add(
            Kind::ModifyDuration,
            "the next draw alone".to_owned(),
            of(player, None),
        );
        for other in [Duration::EndOfTurn, Duration::Indefinite] {
            if Some(other) != lasting {
                add(
                    Kind::ModifyDuration,
                    format!("lasting {other:?}"),
                    of(player, Some(other)),
                );
            }
        }
    }
}

/// The neighbours of an [`Effect::ReplaceUntil`] that the definition check accepts.
pub(super) fn replaced_until(
    replacement: &'static Replacement,
    duration: Duration,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    if let Replaced::PutInto(&objects, zone) = replacement.replaces {
        put_elsewhere(replacement, objects, zone, duration, add);
    } else if let Replaced::EntersFromExile(objects) = replacement.replaces {
        // Also from other zones, but not one that was cast from exile.
        add(
            Kind::ReplacementEvent,
            "exiled if it wasn't cast".to_owned(),
            Effect::ReplaceUntil {
                replacement: leak(Replacement::enters_not_cast(objects, Zone::Exile)),
                duration,
            },
        );
    } else {
        for (_, kind, name, changed) in continuous::replacements(replacement) {
            let changed = Effect::ReplaceUntil {
                replacement: leak(changed),
                duration,
            };
            if accepted(changed) {
                add(kind, name, changed);
            }
        }
    }
    for other in [Duration::EndOfTurn, Duration::Indefinite] {
        if other != duration {
            add(
                Kind::ModifyDuration,
                format!("lasting {other:?}"),
                Effect::ReplaceUntil {
                    replacement,
                    duration: other,
                },
            );
        }
    }
}

/// The neighbours of a lasting replacement of where the objects `objects` accepts go.
fn put_elsewhere(
    replacement: &'static Replacement,
    objects: Filter,
    zone: Zone,
    duration: Duration,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let of = |objects: Filter| Effect::ReplaceUntil {
        replacement: leak(Replacement {
            replaces: Replaced::PutInto(leak(objects), zone),
            ..*replacement
        }),
        duration,
    };
    for (name, changed) in filters_matching(objects, Scope::Battlefield, &|f| accepted(of(f))) {
        add(Kind::ReplacementEvent, name, of(changed));
    }
    // Tokens too, or other players' cards too.
    let cards = Filter::Not(&Filter::Token);
    for (name, wider) in [
        ("cards and tokens", Filter::Owned(&Players::You)),
        ("any player's cards", cards),
    ] {
        if wider != objects {
            add(Kind::ReplacementEvent, name.to_owned(), of(wider));
        }
    }
}

pub(super) fn exiled_instead(
    which: Objects,
    of: Departure,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    objects_of(which, |objects| Effect::ExiledInstead { objects, of }, add);
    let (name, other) = match of {
        Departure::Dying => ("if it would leave", Departure::Leaving),
        Departure::DyingIndefinitely | Departure::Leaving => {
            ("if it would die this turn", Departure::Dying)
        }
    };
    let changed = Effect::ExiledInstead {
        objects: which,
        of: other,
    };
    add(Kind::ReplacementEvent, name.to_owned(), changed);
}
