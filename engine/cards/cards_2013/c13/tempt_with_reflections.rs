// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempt with Reflections {3}{U}
//! Sorcery
//!
//! Tempting offer — Choose target creature you control. Create a token that's a copy of that
//! creature. Each opponent may create a token that's a copy of that creature. For each opponent who
//! does, create a token that's a copy of that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemptWithReflections
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&sequence(&[
            create_copy(you(), target()),
            offer_each(
                each_opponent(),
                &create_copy(that_player(), target()),
                &sequence(&[]),
            ),
            // Your extra tokens are one event, not one for each opponent who accepted.
            create_copies_arriving(
                you(),
                target(),
                Amount::ThatMany,
                None,
                &Arrival::NONE,
            ),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Tempting offer")])
    .card();
