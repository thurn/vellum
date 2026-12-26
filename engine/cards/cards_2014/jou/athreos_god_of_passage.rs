// Generated from the card store by `just card header`: notes go below the end marker.
//! Athreos, God of Passage {1}{W}{B}
//! Legendary Enchantment Creature — God, 5/4
//!
//! Indestructible
//! As long as your devotion to white and black is less than seven, Athreos isn't a creature.
//! Whenever another creature you own dies, return it to your hand unless target opponent pays 3
//! life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AthreosGodOfPassage
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        not_creature_below_devotion(Colors::WHITE.union(Colors::BLACK), 7),
        Ability::triggered(&another_owned_creature_dies())
            .target(&TargetSpec::opponent())
            .effect(&unless(
                &return_to_hand(Objects::TriggeredOnIn(Zone::Graveyard)),
                target_player(),
                Cost::part(&CostPart::Life(3)),
            )),
    ])
    .card();
