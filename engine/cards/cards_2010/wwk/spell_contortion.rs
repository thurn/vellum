// Generated from the card store by `just card header`: notes go below the end marker.
//! Spell Contortion {2}{U}
//! Instant
//!
//! Multikicker {1}{U} (You may pay an additional {1}{U} any number of times as you cast this
//! spell.)
//! Counter target spell unless its controller pays {2}. Draw a card for each time Spell Contortion
//! was kicked.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellContortion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            unless_its_controller_pays(&counter(target()), mana("{2}")),
            Effect::Draw {
                player: you(),
                count: Amount::Paid(PaidAmount::TimesKicked),
            },
        ]))])
    .casting(&[CastingOption::Multikicker(mana("{1}{U}"))])
    .card();
