// Generated from the card store by `just card header`: notes go below the end marker.
//! Armed and Armored {1}{W}
//! Instant
//!
//! Vehicles you control become artifact creatures until end of turn. Choose a Dwarf you control.
//! Attach any number of Equipment you control to it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Equipment you control".
const YOUR_EQUIPMENT: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Equipment),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::ArmedAndArmored
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Vehicle),
            ])),
            &[Modification::AddTypes(
                Types::ARTIFACT.union(Types::CREATURE),
            )],
            Duration::EndOfTurn,
        ),
        choose(
            you(),
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Dwarf),
                Filter::Whose(&Players::You),
            ])),
            Prompt::new(Purpose::Choose).most(1),
        ),
        // The Dwarf is `Each` inside, so choosing the Equipment does not lose it.
        for_each_object(
            those(),
            &sequence(&[
                choose_any_number(you(), YOUR_EQUIPMENT, Prompt::new(Purpose::AttachEach)),
                attach(those(), Objects::Each),
            ]),
        ),
    ]))])
    .card();
