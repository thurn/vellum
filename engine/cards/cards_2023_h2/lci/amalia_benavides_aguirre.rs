// Generated from the card store by `just card header`: notes go below the end marker.
//! Amalia Benavides Aguirre {W}{B}
//! Legendary Creature — Vampire Scout, 2/2
//!
//! Ward—Pay 3 life.
//! Whenever you gain life, Amalia Benavides Aguirre explores. Then destroy all other creatures if
//! its power is exactly 20. (To have this creature explore, reveal the top card of your library.
//! Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature,
//! then put the card back or put it into your graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AmaliaBenavidesAguirre
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::Life(3)])),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE)
            .joined(&[vellum_card::Join::StopThen])
            .effect(&sequence(&[
                explore(this()),
                if_then(
                    Condition::Compare(
                        Amount::Power(Objects::This),
                        Comparison::Equal,
                        Amount::Fixed(20),
                    ),
                    &destroy(Objects::Other(&permanents(Filter::Types(Types::CREATURE)))),
                ),
            ])),
    ])
    .card();
