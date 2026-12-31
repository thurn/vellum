//! Neighbouring values of [`Effect::Bring`]: another object exiled, or another permanent whose
//! leaving ends the exile. What its other instructions bring is fixed by the card's whole clause.

use vellum_card::effect::build::open_attractions;
use vellum_card::{Bring, Effect, Players};

use super::super::super::operands::{objects_in, objects_of, recipients};
use super::Kind;

#[allow(
    clippy::too_many_lines,
    reason = "one exhaustive match, an arm per instruction"
)]
pub(super) fn neighbours(bring: Bring, add: &mut impl FnMut(Kind, String, Effect)) {
    match bring {
        Bring::ExileUntilLeaves { objects, anchor } => {
            let exile =
                |objects, anchor| Effect::Bring(Bring::ExileUntilLeaves { objects, anchor });
            objects_of(objects, |objects| exile(objects, anchor), add);
            for (name, other) in objects_in(anchor, &|anchor| exile(objects, anchor)) {
                add(
                    Kind::EffectObjects,
                    format!("until: {name}"),
                    exile(objects, other),
                );
            }
        }
        Bring::ReturnCountedByType { put, only } => {
            super::battlefield::put_onto(put, &mut |kind, name, changed| {
                if let Effect::PutOntoBattlefield(changed) = changed {
                    // Without a kind that a type limits, the condition is about nothing.
                    let same = (only.iter())
                        .all(|(kind, _)| changed.counters.iter().any(|(given, _)| given == kind));
                    if same {
                        let bring = Bring::ReturnCountedByType { put: changed, only };
                        add(kind, name, Effect::Bring(bring));
                    }
                }
            });
            for (i, (kind, _)) in only.iter().enumerate() {
                let mut fewer = only.to_vec();
                fewer.remove(i);
                let changed = if fewer.is_empty() {
                    Effect::PutOntoBattlefield(put)
                } else {
                    let only = fewer.leak();
                    Effect::Bring(Bring::ReturnCountedByType { put, only })
                };
                let name = format!("with its {} counter whatever it is", kind.name());
                add(Kind::PlacedCounter, name, changed);
            }
        }
        Bring::ReturnCountedByFilter { put, only } => {
            super::battlefield::put_onto(put, &mut |kind, name, changed| {
                if let Effect::PutOntoBattlefield(changed) = changed {
                    // Without a kind that a filter limits, the condition is about nothing.
                    let same = (only.iter())
                        .all(|(kind, _)| changed.counters.iter().any(|(given, _)| given == kind));
                    if same {
                        let bring = Bring::ReturnCountedByFilter { put: changed, only };
                        add(kind, name, Effect::Bring(bring));
                    }
                }
            });
            for (i, (kind, _)) in only.iter().enumerate() {
                let mut fewer = only.to_vec();
                fewer.remove(i);
                let changed = if fewer.is_empty() {
                    Effect::PutOntoBattlefield(put)
                } else {
                    let only = fewer.leak();
                    Effect::Bring(Bring::ReturnCountedByFilter { put, only })
                };
                let name = format!("with its {} counter whatever it is", kind.name());
                add(Kind::PlacedCounter, name, changed);
            }
        }
        Bring::ExileUntilToHand {
            player,
            hit,
            repeat_at,
        } => {
            for repeat_at in [repeat_at.saturating_sub(1), repeat_at.saturating_add(1)] {
                let changed = Bring::ExileUntilToHand {
                    player,
                    hit,
                    repeat_at,
                };
                let name = format!("repeats at {repeat_at}");
                add(Kind::Amount, name, Effect::Bring(changed));
            }
        }
        Bring::OpenAttractions { player, count } => openings(player, count, add),
        Bring::IntoCommandZone(objects) => {
            objects_of(objects, |o| Effect::Bring(Bring::IntoCommandZone(o)), add);
        }
        // Exiled with nothing noted, so that it returns without its counters.
        Bring::ExileNoting(objects) => add(
            Kind::EffectObjects,
            "notes no counters".to_owned(),
            Effect::Exile(objects),
        ),
        Bring::ReturnNoted(put) => {
            super::battlefield::put_onto(put, &mut |kind, name, changed| {
                if let Effect::PutOntoBattlefield(changed) = changed {
                    add(kind, name, Effect::Bring(Bring::ReturnNoted(changed)));
                }
            });
            add(
                Kind::PlacedCounter,
                "without the noted counters".to_owned(),
                Effect::PutOntoBattlefield(put),
            );
        }
        // Not in combat at all.
        Bring::PutBlocking { put, .. } => add(
            Kind::EffectObjects,
            "not blocking".to_owned(),
            Effect::PutOntoBattlefield(put),
        ),
        Bring::SearchZonesOrOutside { .. }
        | Bring::WishOrExile { .. }
        | Bring::WishTwoDifferentOpponentChooses
        | Bring::SearchOutsideSplit { .. }
        | Bring::ExileUntilCastOne { .. }
        | Bring::SizedTokensArriving(..)
        | Bring::SizedTokensOfChosen(_)
        | Bring::TokenWithStats { .. }
        | Bring::TokenWithSizeArriving { .. }
        | Bring::PlayFromOutsideThisTurn
        | Bring::CopiesBlocking(..)
        | Bring::CastAnyNumberFromOutsideFree { .. }
        | Bring::ExchangeHandAndLibrary(_) => {}
    }
}

/// One Attraction fewer or more, or opened by other players.
fn openings(player: Players, count: u8, add: &mut impl FnMut(Kind, String, Effect)) {
    for count in [count.saturating_sub(1), count.saturating_add(1)] {
        add(
            Kind::Amount,
            format!("open {count}"),
            open_attractions(player, count),
        );
    }
    for (name, player) in recipients(player) {
        add(Kind::EffectPlayers, name, open_attractions(player, count));
    }
}
