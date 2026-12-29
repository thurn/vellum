// Generated from the card store by `just card header`: notes go below the end marker.
//! Mutable Explorer {2}{G}
//! Creature — Shapeshifter, 1/1
//!
//! Changeling (This card is every creature type.)
//! When this creature enters, create a tapped Mutavault token. (It's a land with "{T}: Add {C}" and
//! "{1}: This token becomes a 2/2 creature with all creature types until end of turn. It's still a
//! land.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MUTAVAULT: CardDef = Token::Mutavault
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::mana(ManaCost::generic(1))).effect(&modify(
            this(),
            &[
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                Modification::AddEveryCreatureType,
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();

pub static CARD: CardDef = Printed::MutableExplorer
    .keywords(Keywords::CHANGELING)
    .abilities(&[when_enters(&create_tokens_arriving(
        you(),
        &MUTAVAULT,
        Amount::Fixed(1),
        Arrival::TAPPED,
    ))])
    .card()
    .creating(&[&MUTAVAULT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
