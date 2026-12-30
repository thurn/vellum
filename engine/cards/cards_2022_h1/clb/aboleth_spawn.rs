// Generated from the card store by `just card header`: notes go below the end marker.
//! Aboleth Spawn {2}{U}
//! Creature — Fish Horror, 2/3
//!
//! Flash
//! Ward {2}
//! Probing Telepathy — Whenever a creature entering under an opponent's control causes a triggered
//! ability of that creature to trigger, you may copy that ability. You may choose new targets for
//! the copy.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Whenever a creature entering under an opponent's control causes a triggered ability of that
/// creature to trigger".
const CREATURE_ENTERING: Trigger = Trigger::own_entry_causes_a_trigger(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]));

pub static CARD: CardDef = Printed::AbolethSpawn
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&CREATURE_ENTERING)
            .effect(&may(you(), &copy_spell(Objects::TriggeredOn))),
    ])
    .flavor_words(&[FlavorWord::new(1, "Probing Telepathy")])
    .card();
