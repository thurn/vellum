// Generated from the card store by `just card header`: notes go below the end marker.
//! Wormfang Drake {2}{U}
//! Creature — Nightmare Drake, 3/4
//!
//! Flying
//! When this creature enters, sacrifice it unless you exile a creature you control other than this
//! creature.
//! When this creature leaves the battlefield, return the exiled card to the battlefield under its
//! owner's control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static EXILE_ANOTHER: Effect = sequence(&[
    choose_cards_among(
        you(),
        Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::OneOf(&Objects::This)),
            ]),
        },
        1,
    ),
    exile_linked(those()),
]);

pub static CARD: CardDef = Printed::WormfangDrake
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&sequence(&[
            may(you(), &EXILE_ANOTHER),
            if_then(Condition::Not(&Condition::Did), &sacrifice(this())),
        ])),
        Ability::triggered(&Trigger::LEAVES).effect(&return_to_battlefield(exiled_with_this())),
    ])
    .card();
