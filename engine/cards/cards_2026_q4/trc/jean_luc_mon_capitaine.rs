// Generated from the card store by `just card header`: notes go below the end marker.
//! Jean-Luc, Mon Capitaine {2}{U}{R}{W}
//! Legendary Creature — Human Officer, 5/3
//!
//! Flying
//! Federation — Faeries you control enter with an additional +1/+1 counter on them for each
//! creature type among non-Borg creatures you already control.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NON_BORG: Objects = permanents(Filter::All(&[
    creature(),
    yours(),
    Filter::Not(&Filter::Subtype(Subtype::Borg)),
]));

pub static CARD: CardDef = Printed::JeanLucMonCapitaine
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(
        &Replacement::others_enter_with_counters(
            &Filter::All(&[Filter::Subtype(Subtype::Faerie), yours()]),
            CounterKind::PlusOne,
            &Amount::Distinct(Quality::CreatureType, &NON_BORG),
        ),
    )])
    .flavor_words(&[FlavorWord::new(0, "Federation")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Only the creature types already present count for the entering Faerie")
            .interaction(&[Card::ScrybSprites])
            .battlefield(
                P0,
                &[
                    Card::JeanLucMonCapitaine,
                    Prop::GreenCreature,
                    Prop::GreenCreature,
                    Card::Forest,
                ],
            )
            .hand(P0, &[Card::ScrybSprites])
            .actions(&[
                ME.casts(Card::ScrybSprites),
                Resolve,
                ME.counters(Card::ScrybSprites, CounterKind::PlusOne, 3),
            ]),
        Scenario::new("A Kindred Faerie gets counters for Human and Officer but not Borg")
            .interaction(&[Card::Bitterblossom, Card::LocutusOfBorg])
            .battlefield(
                P0,
                &[
                    Card::JeanLucMonCapitaine,
                    Card::LocutusOfBorg,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[Card::Bitterblossom])
            .actions(&[
                ME.casts(Card::Bitterblossom),
                Resolve,
                ME.counters(Card::Bitterblossom, CounterKind::PlusOne, 2),
            ]),
    ];
}
