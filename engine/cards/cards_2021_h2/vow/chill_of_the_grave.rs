// Generated from the card store by `just card header`: notes go below the end marker.
//! Chill of the Grave {2}{U}
//! Instant
//!
//! This spell costs {1} less to cast if you control a Zombie.
//! Tap target creature. It doesn't untap during its controller's next untap step.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 58987506b6ee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChillOfTheGrave
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(1),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Zombie),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::Tap(target()),
                skip_next_untap(target()),
                draw(you(), 1),
            ])),
    ])
    .card();
