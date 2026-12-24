// Generated from the card store by `just card header`: notes go below the end marker.
//! Fledgling Dragon {2}{R}{R}
//! Creature — Dragon, 2/2
//!
//! Flying
//! Threshold — As long as there are seven or more cards in your graveyard, this creature gets +3/+3
//! and has "{R}: This creature gets +1/+0 until end of turn."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FledglingDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
        modifications: &[Modification::ModifyPt(3, 3), Modification::grant(0)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .grants(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
