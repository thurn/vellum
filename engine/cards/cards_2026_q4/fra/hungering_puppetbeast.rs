// Generated from the card store by `just card header`: notes go below the end marker.
//! Hungering Puppetbeast {3}{G}{G}
//! Artifact Creature — Beast Construct, 5/5
//!
//! When this creature enters, create a Heartwood token. (It's a red and green artifact with "{T}:
//! Add {R} or {G}.")
//! {1}, Sacrifice another artifact: Put a +1/+1 counter on this creature. It gains your choice of
//! trample, hexproof, or haste until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::HEARTWOOD;

pub static CARD: CardDef = Printed::HungeringPuppetbeast
    .abilities(&[
        when_enters(&create_tokens(you(), &HEARTWOOD, 1)),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::ARTIFACT))],
        ))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            modify_by_choice(
                this(),
                &[
                    Modification::AddKeywords(Keywords::TRAMPLE),
                    Modification::AddKeywords(Keywords::HEXPROOF),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&HEARTWOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
