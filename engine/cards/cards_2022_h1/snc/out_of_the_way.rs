// Generated from the card store by `just card header`: notes go below the end marker.
//! Out of the Way {3}{U}
//! Instant
//!
//! This spell costs {2} less to cast if it targets a green permanent.
//! Return target nonland permanent an opponent controls to its owner's hand.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 031db75fce99, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OutOfTheWay
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Colors(Colors::GREEN),
                }),
                only: false,
            },
            SpellCost::Less(2),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[return_to_hand(target()), draw(you(), 1)])),
    ])
    .card();
