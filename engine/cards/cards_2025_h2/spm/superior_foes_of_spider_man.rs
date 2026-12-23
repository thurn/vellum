// Generated from the card store by `just card header`: notes go below the end marker.
//! Superior Foes of Spider-Man {2}{R}
//! Creature — Human Rogue Villain, 3/3
//!
//! Trample
//! Whenever you cast a spell with mana value 4 or greater, you may exile the top card of your
//! library. If you do, you may play that card until you exile another card with this creature.
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuperiorFoesOfSpiderMan
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, mana_value_at_least(4))).effect(
            &sequence(&[
                may(you(), &exile_linked(top_of_library(&you(), 1))),
                if_then(
                    if_you_do(),
                    &permit_cast(
                        you(),
                        those(),
                        Duration::UntilAnotherExiledWithThis,
                        CastTerms::PLAIN.played(),
                    ),
                ),
            ]),
        ),
    ])
    .card();
