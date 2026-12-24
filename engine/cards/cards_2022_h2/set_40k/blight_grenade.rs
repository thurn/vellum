// Generated from the card store by `just card header`: notes go below the end marker.
//! Blight Grenade {4}{B}
//! Sorcery
//!
//! Destroy target creature.
//! All creatures get -3/-3 until end of turn.
// End of the generated card header.
// Provisional (unread 027b64758275, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightGrenade
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            destroy(target()),
            modify(
                permanents(Filter::Types(Types::CREATURE)),
                &[Modification::ModifyPt(-3, -3)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
