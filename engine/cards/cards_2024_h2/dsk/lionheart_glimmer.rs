// Generated from the card store by `just card header`: notes go below the end marker.
//! Lionheart Glimmer {3}{W}{W}
//! Enchantment Creature — Cat Glimmer, 2/5
//!
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! Whenever you attack, creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 6e7a8a3b9244, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LionheartGlimmer
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::attack(Players::You)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
