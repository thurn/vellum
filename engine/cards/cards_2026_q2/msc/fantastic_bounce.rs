// Generated from the card store by `just card header`: notes go below the end marker.
//! Fantastic Bounce {3}{U}
//! Sorcery
//!
//! This spell costs {2} less to cast if it targets a tapped creature.
//! Return target nonland permanent to its owner's hand.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 4a0a9f0239e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FantasticBounce
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
                }),
                only: false,
            },
            SpellCost::Less(2),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&sequence(&[return_to_hand(target()), draw(you(), 1)])),
    ])
    .card();
