// Generated from the card store by `just card header`: notes go below the end marker.
//! Restless Vents
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B} or {R}.
//! {1}{B}{R}: Until end of turn, this land becomes a 2/3 black and red Insect creature with menace.
//! It's still a land.
//! Whenever this land attacks, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RestlessVents
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1100,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{1}{B}{R}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(3)),
                Modification::SetColors(Colors::BLACK.union(Colors::RED)),
                Modification::AddKeywords(Keywords::MENACE),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Insect),
            ],
            Duration::EndOfTurn,
        )),
        whenever_attacks(&sequence(&[
            may(you(), &discard(you(), 1)),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
