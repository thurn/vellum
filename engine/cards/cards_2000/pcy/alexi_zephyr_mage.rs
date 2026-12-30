// Generated from the card store by `just card header`: notes go below the end marker.
//! Alexi, Zephyr Mage {3}{U}{U}
//! Legendary Creature — Human Spellshaper, 3/3
//!
//! {X}{U}, {T}, Discard two cards: Return X target creatures to their owners' hands.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlexiZephyrMage
    .abilities(&[Ability::activated(Cost::of(
        mana("{X}{U}"),
        &[
            CostPart::TAP,
            CostPart::Chosen(
                CostAction::Discard,
                Chosen {
                    zone: Zone::Hand,
                    filter: Filter::Any,
                    other: false,
                    measure: Measure::Count(2),
                },
            ),
        ],
    ))
    .target(&TargetSpec::exactly_x(
        TargetKind::Permanent,
        Filter::Types(Types::CREATURE),
    ))
    .effect(&return_to_hand(target()))])
    .card();
