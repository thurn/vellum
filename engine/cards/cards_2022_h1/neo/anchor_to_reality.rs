// Generated from the card store by `just card header`: notes go below the end marker.
//! Anchor to Reality {2}{U}{U}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice an artifact or creature.
//! Search your library for an Equipment or Vehicle card, put that card onto the battlefield, then
//! shuffle. If it has mana value less than the sacrificed permanent's mana value, scry 2.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// A mana value less than the sacrificed permanent's.
const CHEAPER: Filter = Filter::stat(
    Stat::ManaValue,
    Comparison::LessThan,
    StatValue::Amount(&Amount::ManaValue(Objects::Paid(CostAction::Sacrifice))),
);

pub static CARD: CardDef = Printed::AnchorToReality
    .additional_cost(&[CostPart::sacrifice(Filter::Types(
        Types::ARTIFACT.union(Types::CREATURE),
    ))])
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            search(
                you(),
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Equipment),
                    Filter::Subtype(Subtype::Vehicle),
                ]),
                Found::ThatCardOntoBattlefield,
            ),
            if_then(
                Condition::Is(those(), CHEAPER),
                &scry(you(), 2),
            ),
        ])),
    ])
    .card();
