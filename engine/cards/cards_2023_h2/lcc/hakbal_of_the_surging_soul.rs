// Generated from the card store by `just card header`: notes go below the end marker.
//! Hakbal of the Surging Soul {2}{G}{U}
//! Legendary Creature — Merfolk Scout, 3/3
//!
//! At the beginning of combat on your turn, each Merfolk creature you control explores. (Reveal the
//! top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1
//! counter on the exploring creature, then put the card back or put it into your graveyard.)
//! Whenever Hakbal attacks, you may put a land card from your hand onto the battlefield. If you
//! don't, draw a card.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HakbalOfTheSurgingSoul
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &explore(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Merfolk),
                Filter::Whose(&Players::You),
            ]))),
        ),
        whenever_attacks(&sequence(&[
            sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ]),
            if_then(Condition::Not(&Condition::Did), &draw(you(), 1)),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
