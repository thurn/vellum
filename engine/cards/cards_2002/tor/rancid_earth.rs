// Generated from the card store by `just card header`: notes go below the end marker.
//! Rancid Earth {1}{B}{B}
//! Sorcery
//!
//! Destroy target land.
//! Threshold — If there are seven or more cards in your graveyard, instead destroy that land and
//! Rancid Earth deals 1 damage to each creature and each player.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::RancidEarth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(land()))
        .effect(&if_else(
            THRESHOLD,
            &sequence(&[
                destroy(target()),
                Effect::DealDamage {
                    to: Recipients::Both(Players::EachPlayer, permanents(creature())),
                    amount: Amount::Fixed(1),
                },
            ]),
            &destroy(target()),
        ))])
    .flavor_words(&[FlavorWord::instead_if(0, "Threshold")])
    .card();
