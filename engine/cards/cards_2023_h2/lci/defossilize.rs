// Generated from the card store by `just card header`: notes go below the end marker.
//! Defossilize {4}{B}
//! Sorcery
//!
//! Return target creature card from your graveyard to the battlefield. That creature explores, then
//! it explores again. (Reveal the top card of your library. Put that card into your hand if it's a
//! land. Otherwise, put a +1/+1 counter on that creature, then put the card back or put it into
//! your graveyard. Then repeat this process.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Defossilize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            creature(),
            yours(),
        ])))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            explore(those()),
            explore(those()),
        ]))])
    .card();
