// Generated from the card store by `just card header`: notes go below the end marker.
//! Rewrite Regrets {3}{B}
//! Sorcery
//!
//! Return target creature or planeswalker card with mana value 6 or less from your graveyard to the
//! battlefield.
//! Empower Jace 2. (Put two loyalty counters on a Jace token you control. If you don't control one,
//! first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RewriteRegrets
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                Filter::Whose(&Players::You),
                mana_value_at_most(6),
            ]),
        ))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            empower_jace(Amount::Fixed(2)),
        ]))])
    .card()
    .creating(&[&JACE_TOKEN]);
