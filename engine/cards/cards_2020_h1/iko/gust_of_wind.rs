// Generated from the card store by `just card header`: notes go below the end marker.
//! Gust of Wind {3}{U}
//! Sorcery
//!
//! This spell costs {2} less to cast if you control a creature with flying.
//! Return target nonland permanent you don't control to its owner's hand.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 8f2bf635da17, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GustOfWind
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Keywords(Keywords::FLYING),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ))
            .effect(&sequence(&[return_to_hand(target()), draw(you(), 1)])),
    ])
    .card();
