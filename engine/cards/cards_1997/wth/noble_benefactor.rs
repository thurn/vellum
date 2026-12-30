// Generated from the card store by `just card header`: notes go below the end marker.
//! Noble Benefactor {2}{U}
//! Creature — Human Cleric, 2/2
//!
//! When this creature dies, each player may search their library for a card and put that card into
//! their hand. Then each player who searched their library this way shuffles.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NobleBenefactor
    .abilities(
        &[Ability::triggered(&Trigger::DIES).effect(&for_each_player(
            each_player(),
            &may(
                that_player(),
                &search(that_player(), Filter::Any, Found::ToHand),
            ),
        ))],
    )
    .card();
