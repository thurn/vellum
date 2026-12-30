// Generated from the card store by `just card header`: notes go below the end marker.
//! Gamekeeper {3}{G}
//! Creature — Elf, 2/2
//!
//! When this creature dies, you may exile it. If you do, reveal cards from the top of your library
//! until you reveal a creature card. Put that card onto the battlefield and put all other cards
//! revealed this way into your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gamekeeper
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&sequence(&[
        may(you(), &exile(Objects::TriggeredOnIn(Zone::Graveyard))),
        if_then(
            Condition::Did,
            &reveal_until_then(
                you(),
                Filter::Types(Types::CREATURE),
                &Revealed {
                    found: PutTo::Battlefield { tapped: false },
                    rest: LibraryRest::Graveyard,
                    matches: 1,
                },
            ),
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Stop, Join::And])
        .refers(&[
            (1, Reference::It),
            (2, Reference::That(ReferenceNoun::Card)),
        ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
