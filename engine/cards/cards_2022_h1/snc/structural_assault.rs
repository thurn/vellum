// Generated from the card store by `just card header`: notes go below the end marker.
//! Structural Assault {3}{R}{R}
//! Sorcery
//!
//! Destroy all artifacts, then Structural Assault deals damage to each creature equal to the number
//! of artifacts that were put into graveyards from the battlefield this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static WRECKED: Amount = Amount::Tally(
    Players::EachPlayer,
    Tally::ZoneMoves(ZoneMoves::put_into_graveyard(
        &Filter::Types(Types::ARTIFACT),
        Some(Zone::Battlefield),
    )),
    Span::ThisTurn,
);

pub static CARD: CardDef = Printed::StructuralAssault
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::Types(Types::ARTIFACT))),
        Effect::DealDamage {
            to: Recipients::Permanents(permanents(creature())),
            amount: WRECKED,
        },
    ]))])
    .card();
