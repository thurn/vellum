// Generated from the card store by `just card header`: notes go below the end marker.
//! Rose Noble {3}{U}
//! Legendary Creature — Human, 2/3
//!
//! Ward {2}
//! Whenever you cast a Doctor spell or creature spell with doctor's companion, draw a card.
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A Doctor spell or creature spell with doctor's companion."
static DOCTOR_OR_COMPANION: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Doctor),
    Filter::All(&[
        creature(),
        with_commander_keyword(&CommanderKeyword::DoctorsCompanion),
    ]),
]);

pub static CARD: CardDef = Printed::RoseNoble
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::casts(Players::You, DOCTOR_OR_COMPANION))
            .effect(&draw(you(), 1)),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ROSE: &str = Card::RoseNoble;
    const BARBARA: &str = Card::BarbaraWright;

    pub const SCENARIOS: &[Scenario] = &[
        // Barbara Wright is no Doctor.
        Scenario::new("Rose draws for a companion that is no Doctor")
            .interaction(&[BARBARA])
            .battlefield(P0, &[ROSE, Card::Plains, Card::Plains])
            .hand(P0, &[BARBARA])
            .library(P0, &[Card::Island])
            .actions(&[
                ME.casts(BARBARA),
                Resolve,
                ME.has(Zone::Hand, Card::Island, 1),
            ]),
    ];
}
