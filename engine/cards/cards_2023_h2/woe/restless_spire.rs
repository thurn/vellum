// Generated from the card store by `just card header`: notes go below the end marker.
//! Restless Spire
//! Land
//!
//! This land enters tapped.
//! {T}: Add {U} or {R}.
//! {U}{R}: Until end of turn, this land becomes a 2/1 blue and red Elemental creature with "During
//! your turn, this creature has first strike." It's still a land.
//! Whenever this land attacks, scry 1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RestlessSpire
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1010,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{U}{R}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(1)),
                Modification::SetColors(Colors::BLUE.union(Colors::RED)),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Elemental),
                Modification::grant(0),
            ],
            Duration::EndOfTurn,
        )),
        whenever_attacks(&scry(you(), 1)),
    ])
    .grants(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::TurnOf(Players::You)),
        modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
