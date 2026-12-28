//! Neighbours of "the next sorcery spell you cast this turn can be cast as though it had flash".

use vellum_card::{Effect, Filter, KeywordEffect, NextSpellFlash, Players, Zone};

use super::super::super::continuous::rules;
use super::super::super::operands::{counters as object_counters, players};
use super::super::super::targets::{Scope, filters_in};
use super::super::super::{Kind, leak};

/// The next spell given nothing, other players' next spells, the next spell of another kind, and
/// that spell without each thing the card says of it, or with another kind of counter.
pub(super) fn flash(next: NextSpellFlash, add: &mut impl FnMut(Kind, String, Effect)) {
    add(
        Kind::Keyword,
        "next spell is as any other".to_owned(),
        Effect::NOTHING,
    );
    let with = |next| Effect::Keyword(leak(KeywordEffect::NextSpellMayFlash(next)));
    for (name, players) in players(next.players) {
        add(
            Kind::EffectPlayers,
            name,
            with(NextSpellFlash { players, ..next }),
        );
    }
    for (kind, name, rule) in rules(next.flash) {
        let changed = NextSpellFlash {
            flash: leak(rule),
            ..next
        };
        if changed.spells().is_some() {
            add(kind, name, with(changed));
        }
    }
    if next.cant_be_countered {
        let changed = NextSpellFlash {
            cant_be_countered: false,
            ..next
        };
        add(
            Kind::Keyword,
            "next spell can be countered".to_owned(),
            with(changed),
        );
    }
    let Some(counter) = next.enters_with else {
        return;
    };
    let without = NextSpellFlash {
        enters_with: None,
        ..next
    };
    add(
        Kind::PlacedCounter,
        "enters with no counter".to_owned(),
        with(without),
    );
    for (name, counter) in object_counters(counter) {
        let changed = NextSpellFlash {
            enters_with: Some(counter),
            ..next
        };
        add(Kind::PlacedCounter, name, with(changed));
    }
}

/// The next spell of the kind given nothing, another player's, the next spell of another kind, and
/// the next spell of any kind at all.
pub(super) fn protected(
    player: Players,
    spells: Filter,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    add(Kind::Keyword, "no protection".to_owned(), Effect::NOTHING);
    let with = |player, spells| {
        Effect::Keyword(leak(KeywordEffect::NextSpellOfKindCantBeCountered {
            player,
            spells,
        }))
    };
    for (name, player) in players(player) {
        add(Kind::EffectPlayers, name, with(player, spells));
    }
    for (name, spells) in filters_in(spells, Scope::for_zone(Zone::Stack)) {
        add(Kind::EffectObjects, name, with(player, spells));
    }
    add(
        Kind::EffectObjects,
        "next spell of any kind".to_owned(),
        Effect::Keyword(leak(KeywordEffect::NextSpellCantBeCountered(player))),
    );
}
