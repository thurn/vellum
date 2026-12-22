// Generated from the card store by `just card header`: notes go below the end marker.
//! Blight Grenade {4}{B}
//! Sorcery
//!
//! Destroy target creature.
//! All creatures get -3/-3 until end of turn.
// End of the generated card header.
// Phase draft 027b64758275: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
