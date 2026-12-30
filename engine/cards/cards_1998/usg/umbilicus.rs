// Generated from the card store by `just card header`: notes go below the end marker.
//! Umbilicus {4}
//! Artifact
//!
//! At the beginning of each player's upkeep, that player may pay 2 life. If they don't, they return
//! a permanent they control to its owner's hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Umbilicus
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sequence(&[
                may_pay_cost(that_player(), Cost::of_parts(&[CostPart::Life(2)])),
                if_then(
                    Condition::Not(&Condition::Did),
                    &sequence(&[
                        choose(
                            that_player(),
                            permanents_controlled_by(&that_player(), Filter::Any),
                            Prompt::new(Purpose::Choose)
                                .most(1)
                                .places(Place::Hand, Place::None),
                        ),
                        return_to_hand(those()),
                    ]),
                ),
            ]),
        ),
    ])
    .card();
