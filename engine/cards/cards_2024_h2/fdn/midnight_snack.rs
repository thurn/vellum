// Generated from the card store by `just card header`: notes go below the end marker.
//! Midnight Snack {2}{B}
//! Enchantment
//!
//! Raid — At the beginning of your end step, if you attacked this turn, create a Food token. (It's
//! an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
//! {2}{B}, Sacrifice this enchantment: Target opponent loses X life, where X is the amount of life
//! you gained this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::MidnightSnack
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::AttackedThisTurn(you()))
            .effect(&create_tokens(you(), &FOOD, 1)),
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::SACRIFICE]))
            .where_x()
            .target(&TargetSpec::opponent())
            .effect(&Effect::LoseLife {
                player: target_player(),
                amount: Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
            }),
    ])
    .flavor_words(&[FlavorWord::new(0, "Raid")])
    .card()
    .creating(&[&FOOD]);

