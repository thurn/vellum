// Generated from the card store by `just card header`: notes go below the end marker.
//! Momentous Fall {2}{G}{G}
//! Instant
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! You draw cards equal to the sacrificed creature's power, then you gain life equal to its
//! toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICED: Objects = Objects::Paid(CostAction::Sacrifice);
pub static CARD: CardDef = Printed::MomentousFall
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::Power(SACRIFICED),
        },
        Effect::GainLife {
            player: you(),
            amount: Amount::Toughness(SACRIFICED),
        },
    ]))])
    .card();
