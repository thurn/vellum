// Generated from the card store by `just card header`: notes go below the end marker.
//! Potioner's Trove {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
//! {T}: You gain 2 life. Activate only if you've cast an instant or sorcery spell this turn.
// End of the generated card header.
// Provisional (unread 5c4a68516e55, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PotionersTrove
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::TAP)
            .only_if(&Condition::CastSpellThisTurn(
                Players::You,
                &Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
            ))
            .effect(&gain_life(you(), 2)),
    ])
    .card();
