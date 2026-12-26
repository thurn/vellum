//! What an ability asks of what has already happened: Garna, Bloodfist of Keld's "if it was
//! attacking", of a creature that has died, and Deadly Brew's "if you sacrificed a permanent
//! this way".

use super::{one_face, render};
use crate::prelude::*;
use crate::{Subject, TriggerEvent};

/// "Whenever another creature you control dies, draw a card if it was attacking. Otherwise,
/// Garna deals 1 damage to each opponent."
#[test]
fn a_creature_that_died_was_attacking() {
    static GARNA: CardDef = one_face(
        "Test Garna",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .power_toughness(4, 3)
            .abilities(&[Ability::triggered(&Trigger::of(
                TriggerEvent::Dies,
                Subject::Another(Filter::All(&[creature(), yours()])),
            ))
            .effect(&if_else(
                Condition::Is(Objects::TriggeredOn, Filter::Attacking),
                &draw(you(), 1),
                &Effect::DealDamage {
                    to: Recipients::Players(Players::EachOpponent),
                    amount: Amount::Fixed(1),
                },
            ))])],
    );
    let text = render(&GARNA);
    assert!(text.contains("draw a card if it was attacking."), "{text}");
}

/// "Each player sacrifices a creature of their choice. If you sacrificed a permanent this way,
/// draw a card."
#[test]
fn a_permanent_you_sacrificed() {
    static BREW: CardDef = one_face(
        "Test Brew",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&sequence(&[
                sacrifice_chosen(each_player(), creature(), 1),
                if_then(
                    Condition::Compare(
                        Amount::ThoseOf(Players::You),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                    &draw(you(), 1),
                ),
            ]))])],
    );
    let text = render(&BREW);
    assert!(
        text.contains("you sacrificed a permanent this way"),
        "{text}"
    );
}

/// "Any opponent may tap an untapped creature they control. If they do, draw a card."
#[test]
fn any_opponent_may_tap_a_creature() {
    use crate::cost::{Chosen, CostAction, CostPart, Measure};
    static DARE: CardDef = one_face(
        "Test Dare",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&sequence(&[
                for_each_player(
                    Players::EachOpponent,
                    &may_pay_cost(
                        that_player(),
                        Cost::of_parts(&[CostPart::Chosen(
                            CostAction::Tap,
                            Chosen {
                                zone: Zone::Battlefield,
                                filter: creature(),
                                other: false,
                                measure: Measure::Count(1),
                            },
                        )]),
                    ),
                ),
                if_then(Condition::Did, &draw(you(), 1)),
            ]))])],
    );
    let text = render(&DARE);
    assert!(
        text.contains(
            "Any opponent may tap an untapped creature they control. If they do, draw a card."
        ),
        "{text}"
    );
}

/// "Any opponent may sacrifice a creature of their choice. If no one does, draw a card."
#[test]
fn no_opponent_sacrifices() {
    const SOMEONE_DID: Condition = Condition::Compare(
        Amount::ThoseOf(Players::EachOpponent),
        Comparison::AtLeast,
        Amount::Fixed(1),
    );
    static TOLL: CardDef = one_face(
        "Test Toll",
        &[Face::EMPTY
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&sequence(&[
                for_each_player(
                    Players::EachOpponent,
                    &may(
                        that_player(),
                        &sacrifice_chosen(that_player(), creature(), 1),
                    ),
                ),
                if_then(Condition::Not(&SOMEONE_DID), &draw(you(), 1)),
            ]))])],
    );
    let text = render(&TOLL);
    assert!(
        text.contains(
            "Any opponent may sacrifice a creature of their choice. If no one does, draw a card."
        ),
        "{text}"
    );
}
