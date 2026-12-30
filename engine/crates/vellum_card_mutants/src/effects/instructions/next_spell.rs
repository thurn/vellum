//! Neighbours of "the next sorcery spell you cast this turn can be cast as though it had flash",
//! of "... can be cast without paying its mana cost" and of "... has storm".

use vellum_card::effect::{free_spells, storm_spells};
use vellum_card::{
    Amount, Effect, Filter, KeywordEffect, NextSpellEffect, NextSpellFlash, Players, RuleChange,
    Zone,
};

use super::super::super::continuous::rules;
use super::super::super::operands::{amounts, counters as object_counters, players};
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
    let with = |next| {
        Effect::Keyword(leak(KeywordEffect::NextSpell(
            NextSpellEffect::NextSpellMayFlash(next),
        )))
    };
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

/// The next spell paid for as any other, other players' next spells, and the next spell of another
/// kind.
pub(super) fn free(
    player: Players,
    free: &'static RuleChange,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    add(
        Kind::Keyword,
        "next spell is as any other".to_owned(),
        Effect::NOTHING,
    );
    let with = |player, free| {
        Effect::Keyword(leak(KeywordEffect::NextSpell(
            NextSpellEffect::NextSpellFree(player, free),
        )))
    };
    for (name, other) in players(player) {
        add(Kind::EffectPlayers, name, with(other, free));
    }
    for (kind, name, rule) in rules(free) {
        let rule: &'static RuleChange = leak(rule);
        if free_spells(rule).is_some() {
            add(kind, name, with(player, rule));
        }
    }
}

/// The next spell without storm, other players' next spells, and the next spell of another kind.
pub(super) fn storm(
    player: Players,
    mark: &'static RuleChange,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    add(
        Kind::Keyword,
        "next spell is as any other".to_owned(),
        Effect::NOTHING,
    );
    let with = |player, mark| {
        Effect::Keyword(leak(KeywordEffect::NextSpell(
            NextSpellEffect::NextSpellHasStorm(player, mark),
        )))
    };
    for (name, other) in players(player) {
        add(Kind::EffectPlayers, name, with(other, mark));
    }
    for (kind, name, rule) in rules(mark) {
        let rule: &'static RuleChange = leak(rule);
        if storm_spells(rule).is_some() {
            add(kind, name, with(player, rule));
        }
    }
}

/// The next spell without a dynamic reduction, and with neighbouring amounts.
pub(super) fn reduction(amount: Amount, add: &mut impl FnMut(Kind, String, Effect)) {
    add(
        Kind::Keyword,
        "next spell is as any other".to_owned(),
        Effect::NOTHING,
    );
    for (name, other) in amounts(amount) {
        add(
            Kind::Amount,
            name,
            Effect::Keyword(leak(KeywordEffect::NextSpell(
                NextSpellEffect::NextSpellReduction(other),
            ))),
        );
    }
}

/// The next spell without cascade, and the next spell of another kind.
pub(super) fn cascade(spells: Filter, add: &mut impl FnMut(Kind, String, Effect)) {
    add(
        Kind::Keyword,
        "next spell is as any other".to_owned(),
        Effect::NOTHING,
    );
    for (name, other) in filters_in(spells, Scope::for_zone(Zone::Stack)) {
        add(
            Kind::EffectObjects,
            name,
            Effect::Keyword(leak(KeywordEffect::NextSpell(
                NextSpellEffect::NextSpellCascade(other),
            ))),
        );
    }
}
