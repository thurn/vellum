// Generated from the card store by `just card header`: notes go below the end marker.
//! Restless Anchorage
//! Land
//!
//! This land enters tapped.
//! {T}: Add {W} or {U}.
//! {1}{W}{U}: Until end of turn, this land becomes a 2/3 white and blue Bird creature with flying.
//! It's still a land.
//! Whenever this land attacks, create a Map token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::MAP;

pub static CARD: CardDef = Printed::RestlessAnchorage
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0011,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{1}{W}{U}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(3)),
                Modification::SetColors(Colors::WHITE.union(Colors::BLUE)),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Bird),
            ],
            Duration::EndOfTurn,
        )),
        whenever_attacks(&create_tokens(you(), &MAP, 1)),
    ])
    .card()
    .creating(&[&MAP]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
