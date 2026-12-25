// Generated from the card store by `just card header`: notes go below the end marker.
//! Starving Revenant {2}{B}{B}
//! Creature — Spirit Horror, 4/4
//!
//! When this creature enters, surveil 2. Then for each card you put on top of your library, you
//! draw a card and you lose 3 life.
//! Descend 8 — Whenever you draw a card, if there are eight or more permanent cards in your
//! graveyard, target opponent loses 1 life and you gain 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StarvingRevenant
    .abilities(&[
        when_enters(&sequence(&[
            surveil(you(), 2),
            Effect::Draw {
                player: you(),
                count: Amount::KeptOnTop,
            },
            Effect::LoseLife {
                player: you(),
                amount: Amount::Times(3, &Amount::KeptOnTop),
            },
        ])),
        Ability::triggered(&const { Trigger::draws(Players::You) })
            .only_if(&Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::PERMANENT),
                )),
                Comparison::AtLeast,
                Amount::Fixed(8),
            ))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                lose_life(target_player(), 1),
                gain_life(you(), 1),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .flavor_words(&[FlavorWord::new(1, "Descend 8")])
    .card();
