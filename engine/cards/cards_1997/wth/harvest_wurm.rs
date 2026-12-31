// Generated from the card store by `just card header`: notes go below the end marker.
//! Harvest Wurm {1}{G}
//! Creature — Wurm, 3/2
//!
//! When this creature enters, sacrifice it unless you return a basic land card from your graveyard
//! to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarvestWurm
    .abilities(&[when_enters(&sequence(&[
        may_choose(
            you(),
            cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Supertypes(Supertypes::BASIC),
                ]),
            ),
            Prompt::new(Purpose::ReturnToHandCost)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
        if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
    ]))])
    .card();
