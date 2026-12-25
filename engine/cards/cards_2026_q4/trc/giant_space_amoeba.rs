// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Space Amoeba {4}{U}
//! Creature — Germ, 3/3
//!
//! Flying
//! Whenever this creature attacks, target creature defending player controls gets -3/-0 until end
//! of turn, then create a token that's a copy of this creature.
// End of the generated card header.
// Provisional (unread dc6eada09a08, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantSpaceAmoeba
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .that_player_controls(),
        )
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-3, 0)],
                Duration::EndOfTurn,
            ),
            create_copy(you(), this()),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
