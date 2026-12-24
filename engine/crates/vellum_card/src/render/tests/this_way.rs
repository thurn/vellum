//! What an ability asks of what has already happened: Garna, Bloodfist of Keld's "if it was
//! attacking", of a creature that has died.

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
