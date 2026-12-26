// Generated from the card store by `just card header`: notes go below the end marker.
//! Necrite {1}{B}{B}
//! Creature — Thrull, 2/2
//!
//! Whenever this creature attacks and isn't blocked, you may sacrifice it. If you do, destroy
//! target creature defending player controls. It can't be regenerated.
// End of the generated card header.
// Provisional (unread d0f370309ed2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Necrite
    .abilities(&[Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED)
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .that_player_controls(),
        )
        .effect(&sequence(&[
            may(you(), &sacrifice(this())),
            if_then(Condition::Did, &destroy_without_regeneration(target())),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
