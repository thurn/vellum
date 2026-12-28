// Generated from the card store by `just card header`: notes go below the end marker.
//! Endemic Plague {3}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Destroy all creatures that share a creature type with the sacrificed creature. They can't be
//! regenerated.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The sacrificed creature".
const SACRIFICED: Objects = Objects::Paid(CostAction::Sacrifice);

pub static CARD: CardDef = Printed::EndemicPlague
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[
        Ability::spell().effect(&destroy_without_regeneration(permanents(Filter::All(&[
            creature(),
            Filter::SharesCreatureTypeWithObjects(&SACRIFICED),
        ])))),
    ])
    .card();
