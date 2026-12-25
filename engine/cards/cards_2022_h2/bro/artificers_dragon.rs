// Generated from the card store by `just card header`: notes go below the end marker.
//! Artificer's Dragon {6}
//! Artifact Creature — Dragon, 4/4
//!
//! Flying
//! {R}: Artifact creatures you control get +1/+0 until end of turn.
//! Unearth {3}{R}{R} ({3}{R}{R}: Return this card from your graveyard to the battlefield. It gains
//! haste. Exile it at the beginning of the next end step or if it would leave the battlefield.
//! Unearth only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArtificersDragon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::unearth(mana("{3}{R}{R}"), 2),
        Ability::unearth_exile(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
