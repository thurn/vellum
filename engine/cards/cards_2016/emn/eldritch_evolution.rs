// Generated from the card store by `just card header`: notes go below the end marker.
//! Eldritch Evolution {1}{G}{G}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Search your library for a creature card with mana value X or less, where X is 2 plus the
//! sacrificed creature's mana value. Put that card onto the battlefield, then shuffle. Exile
//! Eldritch Evolution.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature card with mana value X or less, where X is 2 plus the sacrificed creature's mana
/// value."
const UP_TO_TWO_MORE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::stat(
        Stat::ManaValue,
        Comparison::AtMost,
        StatValue::Amount(&Amount::Plus(
            2,
            &Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
        )),
    ),
]);

pub static CARD: CardDef = Printed::EldritchEvolution
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell()
        .effect(&sequence(&[
            search(you(), UP_TO_TWO_MORE, Found::OntoBattlefield),
            exile(this()),
        ]))
        .where_x()])
    .card();
