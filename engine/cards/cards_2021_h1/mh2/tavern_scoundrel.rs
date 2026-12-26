// Generated from the card store by `just card header`: notes go below the end marker.
//! Tavern Scoundrel {1}{R}
//! Creature — Human Rogue, 1/3
//!
//! Whenever you win a coin flip, create two Treasure tokens. (They're artifacts with "{T},
//! Sacrifice this token: Add one mana of any color.")
//! {1}, {T}, Sacrifice another permanent: Flip a coin.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::TavernScoundrel
    .abilities(&[
        Ability::triggered(&Trigger::wins_coin_flip(Players::You)).effect(&create_tokens(
            you(),
            &TREASURE,
            2,
        )),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::TAP, CostPart::sacrifice_another(Filter::Any)],
        ))
        .effect(&flip_coin(you())),
    ])
    .card()
    .creating(&[&TREASURE]);
