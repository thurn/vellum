// Generated from the card store by `just card header`: notes go below the end marker.
//! Specter of Mortality {3}{B}{B}
//! Creature — Specter, 3/3
//!
//! Flying
//! When this creature enters, you may exile one or more creature cards from your graveyard. When
//! you do, each other creature gets -X/-X until end of turn, where X is the number of cards exiled
//! this way.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creature cards from your graveyard".
const YOUR_DEAD: Objects = Objects::All {
    zone: Zone::Graveyard,
    filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
};

pub static CARD: CardDef = Printed::SpecterOfMortality
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sequence(&[
            choose_any_number(you(), YOUR_DEAD, Prompt::new(Purpose::Choose)),
            exile(those()),
            reflexive_carrying(if_you_do(), 1, &Amount::Count(&Objects::Those)),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&modify(
            Objects::Other(&permanents(Filter::Types(Types::CREATURE))),
            &[Modification::minus_pt_by(
                &Amount::Carried,
                &Amount::Carried,
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPECTER: &str = Card::SpecterOfMortality;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        // With nothing exiled there is no "when you do", so nothing is put on the stack.
        Scenario::new("Specter of Mortality that exiles nothing has no second trigger")
            .battlefield(P0, &[Card::Swamp; 6])
            .hand(P0, &[SPECTER])
            .graveyard(P0, &[BEARS])
            .actions(&[
                ME.casts(SPECTER),
                Resolve,
                Resolve,
                ME.done_picking(),
                stack(0),
                ME.has(Zone::Graveyard, BEARS, 1),
            ]),
    ];
}
