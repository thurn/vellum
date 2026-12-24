// Generated from the card store by `just card header`: notes go below the end marker.
//! Axebane Ferox {2}{G}{G}
//! Creature — Beast, 4/4
//!
//! Deathtouch, haste
//! Ward—Collect evidence 4. (Whenever this creature becomes the target of a spell or ability an
//! opponent controls, counter it unless that player exiles cards with total mana value 4 or greater
//! from their graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AxebaneFerox
    .keywords(Keywords::DEATHTOUCH.union(Keywords::HASTE))
    .abilities(&[Ability::ward(Cost::collect_evidence(4))])
    .card();
