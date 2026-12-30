// Generated from the card store by `just card header`: notes go below the end marker.
//! Dredge the Mire {3}{B}
//! Sorcery
//!
//! Each opponent chooses a creature card in their graveyard. Put those cards onto the battlefield
//! under your control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PUT: PutOnto = onto_battlefield_under(those(), you());

/// Each opponent chooses in turn order, and then every chosen card is put onto the battlefield at
/// once.
pub static CARD: CardDef = Printed::DredgeTheMire
    .abilities(&[Ability::spell().effect(&sequence(&[
        for_each_player(
            each_opponent(),
            &choose(
                that_player(),
                cards_in(Zone::Graveyard, &Players::ThatPlayer, creature()),
                Prompt::new(Purpose::Choose).most(1),
            ),
        ),
        put_onto_battlefield(&PUT),
    ]))])
    .card();
