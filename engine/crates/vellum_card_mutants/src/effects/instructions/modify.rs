//! Neighbouring values of the instructions that change objects for a duration.

use vellum_card::effect::ByChoice;
use vellum_card::{Duration, Effect, Objects, Players, Subtype, SubtypeWord, TextWords};

use super::super::super::continuous::modify_neighbours;
use super::super::super::operands::{objects, objects_of, recipients};
use super::Kind;

/// The objects an instruction modifies, and its modifications and their duration, each changed
/// in turn.
pub(super) fn modify(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::Modify {
        objects: which,
        modifications,
        duration,
    } = *effect
    else {
        return;
    };
    let mut any_accepted = false;
    for (name, which) in objects(which) {
        let changed = Effect::Modify {
            objects: which,
            modifications,
            duration,
        };
        any_accepted |= super::super::accepted(changed);
        add(Kind::EffectObjects, name, changed);
    }
    for (kind, name, modifications, duration) in modify_neighbours(modifications, duration) {
        let changed = if modifications.is_empty() {
            Effect::NOTHING
        } else {
            Effect::Modify {
                objects: which,
                modifications,
                duration,
            }
        };
        any_accepted |= super::super::accepted(changed);
        add(kind, name, changed);
    }
    if !any_accepted {
        add(
            Kind::ModifyModification,
            "drop all".to_owned(),
            Effect::NOTHING,
        );
    }
}

/// The objects an effect gives the chosen keyword, the keywords it offers and the duration,
/// each changed in turn.
pub(super) fn by_choice(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::ModifyByChoice(by) = *effect else {
        return;
    };
    for (name, objects) in objects(by.objects) {
        let changed = Effect::ModifyByChoice(ByChoice { objects, ..by });
        add(Kind::EffectObjects, name, changed);
    }
    for (kind, name, choices, duration) in modify_neighbours(by.choices, by.duration) {
        let changed = Effect::ModifyByChoice(ByChoice {
            choices,
            duration,
            ..by
        });
        add(kind, name, changed);
    }
}

/// The two objects whose rules text an instruction exchanges, each changed in turn, and an exchange
/// that never ends in place of one that its source keeps going.
pub(super) fn exchange_rules_text(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::ExchangeRulesText(first, second, duration) = *effect else {
        return;
    };
    for (name, first) in objects(first) {
        let mutant = Effect::ExchangeRulesText(first, second, duration);
        add(Kind::EffectObjects, name, mutant);
    }
    if duration != Duration::Indefinite {
        let mutant = Effect::ExchangeRulesText(first, second, Duration::Indefinite);
        let name = "lasting Indefinite".to_owned();
        add(Kind::TextChangeDuration, name, mutant);
    }
}

/// The objects whose text an instruction changes, and whether the change lasts the turn or
/// indefinitely, each changed in turn.
pub(super) fn change_text(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::ChangeText {
        objects: which,
        words,
        duration,
    } = *effect
    else {
        return;
    };
    for (name, which) in objects(which) {
        let objects = which;
        add(
            Kind::EffectObjects,
            name,
            Effect::ChangeText {
                objects,
                words,
                duration,
            },
        );
    }
    if let TextWords::CreatureTypesTo(to) = words {
        let other = if to.printed() == Subtype::Elf {
            Subtype::Goblin
        } else {
            Subtype::Elf
        };
        add(
            Kind::TextChangeWord,
            format!("to {}", other.name()),
            Effect::ChangeText {
                objects: which,
                words: TextWords::CreatureTypesTo(SubtypeWord::new(other)),
                duration,
            },
        );
    }
    for other in [Duration::EndOfTurn, Duration::Indefinite] {
        if other != duration {
            let (objects, duration) = (which, other);
            let mutant = Effect::ChangeText {
                objects,
                words,
                duration,
            };
            add(
                Kind::TextChangeDuration,
                format!("lasting {other:?}"),
                mutant,
            );
        }
    }
}

/// The player an instruction exchanges life totals with, changed.
pub(super) fn exchange_life(with: Players, add: &mut impl FnMut(Kind, String, Effect)) {
    for (name, with) in recipients(with) {
        add(Kind::EffectPlayers, name, Effect::ExchangeLife { with });
    }
}

/// The player whose life total is exchanged with a creature's power or toughness, and the
/// creature, changed.
pub(super) fn exchange_life_and_stat(
    player: Players,
    object: Objects,
    build: fn(Players, Objects) -> Effect,
    add: &mut impl FnMut(Kind, String, Effect),
) {
    for (name, player) in recipients(player) {
        add(Kind::EffectPlayers, name, build(player, object));
    }
    let exchange = |object| build(player, object);
    objects_of(object, exchange, add);
}

/// Each keyword that [`KeywordEffect::ModifyAtRandom`](vellum_card::KeywordEffect) may choose, given
/// every time.
pub(super) fn at_random(by: ByChoice, add: &mut impl FnMut(Kind, String, Effect)) {
    for (n, choice) in by.choices.iter().enumerate() {
        add(
            Kind::ModifyModification,
            format!("always choice {}", n + 1),
            Effect::Modify {
                objects: by.objects,
                modifications: std::slice::from_ref(choice),
                duration: by.duration,
            },
        );
    }
}
