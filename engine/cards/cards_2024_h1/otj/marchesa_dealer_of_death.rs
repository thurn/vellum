// Generated from the card store by `just card header`: notes go below the end marker.
//! Marchesa, Dealer of Death {U}{B}{R}
//! Legendary Creature — Human Rogue, 3/4
//!
//! Whenever you commit a crime, you may pay {1}. If you do, look at the top two cards of your
//! library. Put one of them into your hand and the other into your graveyard. (Targeting opponents,
//! anything they control, and/or cards in their graveyards is a crime.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarchesaDealerOfDeath
    .abilities(&[
        Ability::triggered(&Trigger::YOU_COMMIT_A_CRIME).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(
                if_you_do(),
                &dig_choose(
                    you(),
                    2,
                    &Choose {
                        count: 1,
                        up_to: false,
                        filter: Filter::Any,
                        to: PutTo::Hand { reveal: false },
                        different: None,
                    },
                    LibraryRest::Graveyard,
                ),
            ),
        ])),
    ])
    .card();
