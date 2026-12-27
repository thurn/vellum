// Generated from the card store by `just card header`: notes go below the end marker.
//! Tromp the Domains {5}{G}
//! Sorcery
//!
//! Domain — Until end of turn, creatures you control gain trample and get +1/+1 for each basic land
//! type among lands you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DOMAIN: Amount = Amount::Distinct(
    Quality::BasicLandType,
    &permanents(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::TrompTheDomains
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[creature(), Filter::Whose(&Players::You)])),
        &[
            Modification::AddKeywords(Keywords::TRAMPLE),
            Modification::plus_pt_by(&DOMAIN, &DOMAIN),
        ],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Domain")])
    .card();
