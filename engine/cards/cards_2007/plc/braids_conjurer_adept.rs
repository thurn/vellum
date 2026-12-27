// Generated from the card store by `just card header`: notes go below the end marker.
//! Braids, Conjurer Adept {2}{U}{U}
//! Legendary Creature — Human Wizard, 2/2
//!
//! At the beginning of each player's upkeep, that player may put an artifact, creature, or land
//! card from their hand onto the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BraidsConjurerAdept
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sequence(&[
                may_choose_hidden(
                    that_player(),
                    cards_in(
                        Zone::Hand,
                        &that_player(),
                        Filter::Types(Types::ARTIFACT.union(Types::CREATURE).union(Types::LAND)),
                    ),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ]),
        ),
    ])
    .card();
