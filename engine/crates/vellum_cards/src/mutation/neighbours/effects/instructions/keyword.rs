//! Neighbours of the instructions that keywords define ([`KeywordEffect`]).

use vellum_card::prelude::may;
use vellum_card::{Effect, KeywordEffect, Objects, Players};

use super::super::super::operands::{amounts, chooser, objects_in, player_count, players};
use super::super::super::{Kind, leak};

pub(super) fn keyword(effect: &'static KeywordEffect, add: &mut impl FnMut(Kind, String, Effect)) {
    match *effect {
        KeywordEffect::Bolster { player, count } => player_count(
            player,
            count,
            |player, count| Effect::Keyword(leak(KeywordEffect::Bolster { player, count })),
            add,
        ),
        KeywordEffect::Blight { player, count } => player_count(
            player,
            count,
            |player, count| Effect::Keyword(leak(KeywordEffect::Blight { player, count })),
            add,
        ),
        KeywordEffect::Connive { objects, count } => {
            for (name, count) in amounts(count) {
                let changed = KeywordEffect::Connive { objects, count };
                add(Kind::Amount, name, Effect::Keyword(leak(changed)));
            }
            let connive =
                |objects| Effect::Keyword(leak(KeywordEffect::Connive { objects, count }));
            for (name, objects) in objects_in(objects, &connive) {
                add(Kind::EffectObjects, name, connive(objects));
            }
        }
        KeywordEffect::Learn(player) => {
            for (name, player) in players(player) {
                let changed = KeywordEffect::Learn(player);
                add(Kind::EffectPlayers, name, Effect::Keyword(leak(changed)));
            }
        }
        // Fabricate's neighbours are the N on each side of it.
        KeywordEffect::Fabricate { count, token } => {
            for count in [count.wrapping_sub(1), count.saturating_add(1)] {
                if count <= 5 {
                    let effect = Effect::Keyword(leak(KeywordEffect::Fabricate { count, token }));
                    add(Kind::Amount, format!("fabricate {count}"), effect);
                }
            }
        }
        // Make the clash optional, and also test another opponent expression.
        KeywordEffect::Clash { opponent } => clash(effect, opponent, add),
        // Exploit has no field to change. Soulbond fixes which two objects become paired.
        KeywordEffect::Pair { .. } | KeywordEffect::Exploit => {}
        KeywordEffect::Echo => add(Kind::Keyword, "no echo".to_owned(), Effect::NOTHING),
        KeywordEffect::ExileFaceDown(which) => exile_face_down(which, add),
        KeywordEffect::BecomeRenowned(objects_now) => {
            let renowned = |o| Effect::Keyword(leak(KeywordEffect::BecomeRenowned(o)));
            for (name, changed) in objects_in(objects_now, &renowned) {
                let changed = KeywordEffect::BecomeRenowned(changed);
                add(Kind::EffectObjects, name, Effect::Keyword(leak(changed)));
            }
        }
        KeywordEffect::BecomeSaddled(objects_now) => {
            let saddled = |o| Effect::Keyword(leak(KeywordEffect::BecomeSaddled(o)));
            for (name, changed) in objects_in(objects_now, &saddled) {
                let changed = KeywordEffect::BecomeSaddled(changed);
                add(Kind::EffectObjects, name, Effect::Keyword(leak(changed)));
            }
        }
        KeywordEffect::Populate { player } => {
            for (name, player) in players(player) {
                let changed = KeywordEffect::Populate { player };
                add(Kind::EffectPlayers, name, Effect::Keyword(leak(changed)));
            }
        }
        KeywordEffect::Incubate {
            player,
            count,
            token,
        } => player_count(
            player,
            count,
            |player, count| {
                Effect::Keyword(leak(KeywordEffect::Incubate {
                    player,
                    count,
                    token,
                }))
            },
            add,
        ),
        KeywordEffect::CreateAttached { player, token, to } => {
            for (name, player) in players(player) {
                let changed = KeywordEffect::CreateAttached { player, token, to };
                add(Kind::EffectPlayers, name, Effect::Keyword(leak(changed)));
            }
            let attached =
                |to| Effect::Keyword(leak(KeywordEffect::CreateAttached { player, token, to }));
            for (name, to) in objects_in(to, &attached) {
                let changed = KeywordEffect::CreateAttached { player, token, to };
                add(
                    Kind::EffectObjects,
                    format!("to: {name}"),
                    Effect::Keyword(leak(changed)),
                );
            }
        }
    }
}

fn clash(
    effect: &'static KeywordEffect,
    opponent: Players,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    add(
        Kind::Keyword,
        "may clash".to_owned(),
        may(Players::You, leak(Effect::Keyword(effect))),
    );
    for (name, opponent) in chooser(opponent) {
        let changed = KeywordEffect::Clash { opponent };
        add(Kind::EffectPlayers, name, Effect::Keyword(leak(changed)));
    }
}

fn exile_face_down(which: Objects, add: &mut impl FnMut(Kind, String, Effect)) {
    add(
        Kind::Keyword,
        "exile face up".to_owned(),
        Effect::Exile(which),
    );
    let down = |o| Effect::Keyword(leak(KeywordEffect::ExileFaceDown(o)));
    for (name, objects) in objects_in(which, &down) {
        add(Kind::EffectObjects, name, down(objects));
    }
}
