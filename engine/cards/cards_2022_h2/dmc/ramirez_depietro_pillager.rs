// Generated from the card store by `just card header`: notes go below the end marker.
//! Ramirez DePietro, Pillager {2}{U}{B}
//! Legendary Creature — Human Pirate, 4/3
//!
//! When Ramirez DePietro enters, you lose 2 life and create two Treasure tokens.
//! Whenever one or more Pirates you control deal combat damage to a player, exile the top card of
//! that player's library. You may cast that card for as long as it remains exiled.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const PIRATES: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Pirate),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::RamirezDepietroPillager
    .abilities(&[
        when_enters(&sequence(&[
            lose_life(you(), 2),
            create_tokens(you(), &TREASURE, 2),
        ])),
        Ability::triggered(&const { Trigger::combat_damage_batch(PIRATES, Players::EachPlayer) })
            .effect(&sequence(&[
                exile(top_of_library(&Players::ThatPlayer, 1)),
                permit_cast(you(), those(), Duration::Indefinite, CastTerms::PLAIN),
            ])),
    ])
    .wordings(&[Wording::of(0).says_you_at(&[0]).joined(&[Join::And])])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
