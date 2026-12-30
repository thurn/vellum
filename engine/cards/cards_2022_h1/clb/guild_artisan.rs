// Generated from the card store by `just card header`: notes go below the end marker.
//! Guild Artisan {1}{R}
//! Legendary Enchantment — Background
//!
//! Commander creatures you own have "Whenever this creature attacks a player, if no opponent has
//! more life than that player, you create two Treasure tokens." (They're artifacts with "{T},
//! Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::GuildArtisan
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Commander,
            Filter::Owned(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .wordings(&[Wording::of_grant(0).says_you()])
    .grants(&[
        Ability::triggered(&Trigger::ATTACKS.attacking(Players::EachOpponent))
            .only_if(&Condition::DefenderAtMaxOpponentLife)
            .effect(&create_tokens(you(), &TREASURE, 2)),
    ])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
