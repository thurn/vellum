// Generated from the card store by `just card header`: notes go below the end marker.
//! Restless Reef
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U} or {B}.
//! {2}{U}{B}: Until end of turn, this land becomes a 4/4 blue and black Shark creature with
//! deathtouch. It's still a land.
//! Whenever this land attacks, target player mills four cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RestlessReef
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_0110,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{2}{U}{B}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                Modification::SetColors(Colors::BLUE.union(Colors::BLACK)),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Shark),
            ],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 4)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
