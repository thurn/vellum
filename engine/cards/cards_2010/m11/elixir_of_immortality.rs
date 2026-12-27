// Generated from the card store by `just card header`: notes go below the end marker.
//! Elixir of Immortality {1}
//! Artifact
//!
//! {2}, {T}: You gain 5 life. Shuffle this artifact and your graveyard into their owner's library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "This artifact and your graveyard", which go to their owners' libraries together.
const SHUFFLED: Objects = Objects::And(&Objects::This, &graveyard_of(&Players::You));

pub static CARD: CardDef = Printed::ElixirOfImmortality
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP])).effect(&sequence(&[
            gain_life(you(), 5),
            // Another player's Elixir makes both players shuffle, each their own library.
            // Yours is one shuffle of one library.
            if_else(
                Condition::Is(this(), Filter::Owned(&Players::EachOpponent)),
                &sequence(&[
                    shuffle_into(Players::OwnerOf(this()), this()),
                    shuffle_into(you(), graveyard_of(&Players::You)),
                ]),
                &shuffle_into(you(), SHUFFLED),
            ),
        ])),
    ])
    .card();
