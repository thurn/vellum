//! Neighbours of single keyword instructions, apart from the match that picks them.

use vellum_card::{Amount, CardDef, Effect, Filter, KeywordEffect, Objects, Players, Zone};

use super::super::super::super::operands::{amounts, objects_in, players};
use super::super::super::super::targets::{Scope, filters_in};
use super::super::super::super::{Kind, leak};
use super::other_players;

/// Investigate's neighbours are other players and one time fewer or more.
pub(super) fn investigate(
    player: Players,
    count: u8,
    token: &'static CardDef,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let investigate = |player, count| KeywordEffect::Investigate {
        player,
        count,
        token,
    };
    other_players(player, |player| investigate(player, count), add);
    for count in [count.wrapping_sub(1), count.saturating_add(1)] {
        if count <= 5 {
            let effect = Effect::Keyword(leak(investigate(player, count)));
            add(Kind::Amount, format!("investigate {count} times"), effect);
        }
    }
}

/// The neighbours of the replacement of where a player's next spell goes: other players, other
/// spells, and spells cast from another zone.
pub(super) fn next_resolve(
    player: Players,
    spells: Filter,
    from: Zone,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let to_hand = |player, spells, from| {
        Effect::Keyword(leak(KeywordEffect::NextResolveToHand {
            player,
            spells,
            from,
        }))
    };
    for (name, player) in players(player) {
        add(Kind::EffectPlayers, name, to_hand(player, spells, from));
    }
    for (name, spells) in filters_in(spells, Scope::for_zone(Zone::Stack)) {
        add(Kind::EffectObjects, name, to_hand(player, spells, from));
    }
    let (name, elsewhere) = if from == Zone::Hand {
        ("cast from a graveyard", Zone::Graveyard)
    } else {
        ("cast from a hand", Zone::Hand)
    };
    add(
        Kind::EffectObjects,
        name.to_owned(),
        to_hand(player, spells, elsewhere),
    );
}

/// Beholding's neighbours are none at all and one of another quality.
pub(super) fn behold(quality: Filter, add: &mut impl FnMut(Kind, String, Effect)) {
    add(Kind::Keyword, "no behold".to_owned(), Effect::NOTHING);
    for (name, filter) in filters_in(quality, Scope::for_zone(Zone::Hand)) {
        let filter = leak(filter);
        let changed = Effect::Keyword(leak(KeywordEffect::Behold { filter }));
        add(Kind::EffectObjects, name, changed);
    }
}

/// Champion's neighbours are no choice at all and another quality.
pub(super) fn champion(quality: Filter, add: &mut impl FnMut(Kind, String, Effect)) {
    add(Kind::Keyword, "no champion".to_owned(), Effect::NOTHING);
    for (name, filter) in filters_in(quality, Scope::for_zone(Zone::Battlefield)) {
        let filter = leak(filter);
        let changed = Effect::Keyword(leak(KeywordEffect::Champion { filter }));
        add(Kind::EffectObjects, name, changed);
    }
}

/// Endure's neighbours are the N on each side of it and other permanents.
pub(super) fn endure(
    objects: Objects,
    count: Amount,
    token: &'static CardDef,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    let endure = |objects, count| {
        Effect::Keyword(leak(KeywordEffect::Endure {
            objects,
            count,
            token,
        }))
    };
    for (name, count) in amounts(count) {
        add(Kind::Amount, name, endure(objects, count));
    }
    for (name, objects) in objects_in(objects, &|objects| endure(objects, count)) {
        add(Kind::EffectObjects, name, endure(objects, count));
    }
}
