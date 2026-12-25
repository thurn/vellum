// Generated from the card store by `just card header`: notes go below the end marker.
//! Ooze Spill {1}{U}{U}
//! Instant
//!
//! Counter target spell. Create a Mutagen token. (It's an artifact with "{1}, {T}, Sacrifice this
//! token: Put a +1/+1 counter on target creature. Activate only as a sorcery.")
// End of the generated card header.
// Provisional (unread 68deacd4bd93, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::MUTAGEN;

pub static CARD: CardDef = Printed::OozeSpill
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            create_tokens(you(), &MUTAGEN, 1),
        ]))])
    .card()
    .creating(&[&MUTAGEN]);
