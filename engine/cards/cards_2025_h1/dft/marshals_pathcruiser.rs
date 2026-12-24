// Generated from the card store by `just card header`: notes go below the end marker.
//! Marshals' Pathcruiser {3}
//! Artifact — Vehicle, 6/5
//!
//! When this Vehicle enters, search your library for a basic land card, reveal it, put it into your
//! hand, then shuffle.
//! Exhaust — {W}{U}{B}{R}{G}: This Vehicle becomes an artifact creature. Put two +1/+1 counters on
//! it. (Activate each exhaust ability only once.)
//! Crew 5
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarshalsPathcruiser
    .abilities(&[
        when_enters(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealToHand,
        )),
        Ability::activated(Cost::mana(mana("{W}{U}{B}{R}{G}")))
            .exhaust()
            .effect(&sequence(&[
                modify(
                    this(),
                    &[Modification::AddTypes(
                        Types::ARTIFACT.union(Types::CREATURE),
                    )],
                    Duration::Indefinite,
                ),
                add_counters(this(), CounterKind::PlusOne, 2),
            ])),
        Ability::crew(5),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
