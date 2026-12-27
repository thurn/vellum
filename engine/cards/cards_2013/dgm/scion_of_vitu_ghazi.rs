// Generated from the card store by `just card header`: notes go below the end marker.
//! Scion of Vitu-Ghazi {3}{W}{W}
//! Creature — Elemental, 4/4
//!
//! When this creature enters, if you cast it from your hand, create a 1/1 white Bird creature token
//! with flying, then populate. (Create a token that's a copy of a creature token you control.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Scion of Vitu-Ghazi
static BIRD: CardDef = Token::BirdTokenW.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::ScionOfVituGhazi
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::CastFrom(Objects::This, Zone::Hand))
        .effect(&sequence(&[create_tokens(you(), &BIRD, 1), populate()]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&BIRD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCION: &str = Card::ScionOfVituGhazi;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Scion of Vitu-Ghazi cast from hand makes a Bird and populates it")
                .battlefield(P0, &[Card::Plains; 5])
                .hand(P0, &[SCION])
                .actions(&[
                    ME.casts(SCION),
                    Resolve,
                    Resolve,
                    ME.controls("Bird Token", 2),
                    ME.token_pt("Bird Token", 1, 1),
                ]),
        ];
}
