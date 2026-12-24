// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodwraith Strangler {2}{B}{G}
//! Creature — Plant Zombie, 2/2
//!
//! Exile a creature card from your graveyard: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 858b53cf86c0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WoodwraithStrangler
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::exile(
        1,
        Zone::Graveyard,
        Filter::Types(Types::CREATURE),
    )]))
    .effect(&regenerate(this()))])
    .card();
