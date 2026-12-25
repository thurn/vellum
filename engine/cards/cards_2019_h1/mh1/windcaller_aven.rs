// Generated from the card store by `just card header`: notes go below the end marker.
//! Windcaller Aven {4}{U}{U}
//! Creature — Bird Wizard, 4/3
//!
//! Flying
//! Cycling {U} ({U}, Discard this card: Draw a card.)
//! When you cycle this card, target creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread fef79f3051d6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WindcallerAven
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::cycling(mana("{U}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
