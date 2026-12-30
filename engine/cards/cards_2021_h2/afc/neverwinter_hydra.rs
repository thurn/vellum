// Generated from the card store by `just card header`: notes go below the end marker.
//! Neverwinter Hydra {X}{X}{G}{G}
//! Creature — Hydra, 0/0
//!
//! As this creature enters, roll X d6. It enters with a number of +1/+1 counters on it equal to the
//! total of those results.
//! Trample
//! Ward {4} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {4}.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NeverwinterHydra
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_rolled_counters(&Amount::X, 6)),
        Ability::ward(Cost::mana(mana("{4}"))),
    ])
    .wordings(&[Wording::of(0).before_keywords()])
    .card();
