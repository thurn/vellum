// Generated from the card store by `just card header`: notes go below the end marker.
//! Spell Swindle {3}{U}{U}
//! Instant
//!
//! Counter target spell. Create X Treasure tokens, where X is that spell's mana value. (They're
//! artifacts with "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread 0b49df5cfdc8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::SpellSwindle
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            create_tokens_arriving(you(), &TREASURE, Amount::ManaValue(target()), Arrival::NONE),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .card()
    .creating(&[&TREASURE]);
