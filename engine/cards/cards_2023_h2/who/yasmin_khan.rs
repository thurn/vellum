// Generated from the card store by `just card header`: notes go below the end marker.
//! Yasmin Khan {3}{R}
//! Legendary Creature — Human Detective, 3/3
//!
//! {T}: Exile the top card of your library. Until your next end step, you may play it.
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YasminKhan
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::UntilYourNextEndStep,
                CastTerms::PLAIN.played(),
            ),
        ])),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .card();
