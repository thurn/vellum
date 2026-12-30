//! Counting the Auras on the source, and a goad its controller may make.

use crate::prelude::{
    Ability, Amount, Comparison, Condition, Filter, Objects, Players, Subtype, draw, goad, if_then,
    may, permanents, this, you,
};
use crate::render::render_ability;

/// Timber Paladin's threshold: every Aura on the source counts.
#[test]
fn counting_every_aura_on_the_source_says_it_is_enchanted() {
    static ABILITY: Ability = Ability::spell().effect(&if_then(
        Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Aura),
                Filter::AttachedTo(&Objects::This),
            ]))),
            Comparison::Equal,
            Amount::Fixed(2),
        ),
        &draw(you(), 1),
    ));
    assert_eq!(
        render_ability(&ABILITY),
        "If this spell is enchanted by exactly two Auras, draw a card."
    );
}

/// A count of only the Auras you control says so.
#[test]
fn counting_only_your_auras_does_not_say_every_aura() {
    static ABILITY: Ability = Ability::spell().effect(&if_then(
        Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Aura),
                Filter::AttachedTo(&Objects::This),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::Equal,
            Amount::Fixed(2),
        ),
        &draw(you(), 1),
    ));
    assert!(!render_ability(&ABILITY).contains("is enchanted by"));
}

/// The controller goads, so "you may goad" and not "you may have goad".
#[test]
fn a_goad_you_may_make_is_your_own_action() {
    static ABILITY: Ability = Ability::spell().effect(&may(you(), &goad(this())));
    let text = render_ability(&ABILITY);
    assert!(text.starts_with("You may goad "), "{text}");
}
