//! Permanents that return as something else, cards exiled with a permanent, and damage prevented
//! for cards milled, against Enduring Courage, Ghost Vacuum, The Mindskinner and Valgavoth,
//! Terror Eater.

use super::{one_face, render};
use crate::effect::Recipients;
use crate::prelude::*;

#[test]
fn a_creature_returns_as_an_enchantment() {
    static COURAGE: CardDef = one_face(
        "Test Courage",
        &[Face::EMPTY
            .types(Types::CREATURE.union(Types::ENCHANTMENT))
            .power_toughness(3, 3)
            .abilities(&[returns_as_an_enchantment()])],
    );
    assert_eq!(
        render(&COURAGE),
        "When this permanent dies, if it was a creature, return it to the battlefield under its \
         owner's control. It's an enchantment."
    );
}

#[test]
fn cards_exiled_with_an_artifact_return_as_spirits() {
    static SPIRITS: PutOnto = PutOnto {
        objects: matching(&exiled_with_this(), creature()),
        under: Some(Players::You),
        tapped: false,
        linked: false,
        attacking: None,
        counters: &[(CounterKind::Flying, Amount::Fixed(1))],
        changed: &[
            Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
            Modification::AddSubtype(Subtype::Spirit),
        ],
        attacking_if: None,
    };
    static VACUUM: CardDef = one_face(
        "Test Vacuum",
        &[Face::EMPTY
            .types(Types::ARTIFACT)
            .abilities(&[Ability::activated(Cost::TAP).effect(&put_onto_battlefield(&SPIRITS))])],
    );
    assert_eq!(
        render(&VACUUM),
        "{T}: Put each creature card exiled with this artifact onto the battlefield under your \
         control with a flying counter on it. Each of them is a 1/1 Spirit in addition to its \
         other types."
    );
}

#[test]
fn damage_is_prevented_for_a_mill() {
    static MATCHING: DamageMatch = DamageMatch {
        source: yours(),
        to: Some(Recipients::Players(Players::EachOpponent)),
        combat: None,
    };
    static SKINNER: CardDef = one_face(
        "Test Skinner",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::replacing(&Replacement::prevents_damage_to_mill(
                &MATCHING,
                Players::EachOpponent,
            ))])],
    );
    assert_eq!(
        render(&SKINNER),
        "If a source you control would deal damage to an opponent, prevent that damage and each \
         opponent mills that many cards."
    );
}

#[test]
fn cards_exiled_with_a_creature_are_played_for_life() {
    static PLAY: RuleChange = RuleChange {
        players: Players::You,
        what: Governed::CastExiledWithThis {
            flash: false,
            any_mana: false,
            lands: true,
            pay_life: true,
        },
        when: When::AsUsual,
    };
    static EATER: CardDef = one_face(
        "Test Eater",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::rule_change(&PLAY).only_if(&Condition::TurnOf(Players::You))])],
    );
    assert_eq!(
        render(&EATER),
        "During your turn, you may play cards exiled with this enchantment. If you cast a spell \
         this way, pay life equal to its mana value rather than pay its mana cost."
    );
}
