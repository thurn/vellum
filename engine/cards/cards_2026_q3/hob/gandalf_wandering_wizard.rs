// Generated from the card store by `just card header`: notes go below the end marker.
//! Gandalf, Wandering Wizard {4}{U}
//! Legendary Creature — Avatar Wizard, 4/5
//!
//! Ward {3} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {3}.)
//! {6}: Gandalf's owner shuffles him into their library and draws three cards.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GandalfWanderingWizard
    .abilities(&[
        Ability::ward(Cost::mana(mana("{3}"))),
        Ability::activated(Cost::mana(mana("{6}"))).effect(&sequence(&[
            shuffle_into(owner_of(this()), this()),
            draw(owner_of(those()), 3),
        ])),
    ])
    .wordings(&[Wording::of(1).says_owner_shuffles()])
    .card();
