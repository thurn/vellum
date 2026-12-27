// Generated from the card store by `just card header`: notes go below the end marker.
//! Scrap Trawler {3}
//! Artifact Creature — Construct, 3/2
//!
//! Whenever this creature dies or another artifact you control is put into a graveyard from the
//! battlefield, return to your hand target artifact card in your graveyard with lesser mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "This creature dies or another artifact you control is put into a graveyard from the
/// battlefield".
const DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::ThisOr(Filter::All(&[Filter::Types(Types::ARTIFACT), yours()])),
);

pub static CARD: CardDef = Printed::ScrapTrawler
    .abilities(&[Ability::triggered(&DIES)
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            yours(),
            Filter::stat(
                Stat::ManaValue,
                Comparison::LessThan,
                StatValue::Amount(&Amount::ManaValue(Objects::TriggeredOn)),
            ),
        ])))
        .effect(&return_to_hand(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A lesser artifact returns and one of equal mana value stays")
                .battlefield(
                    P0,
                    &[
                        Card::ScrapTrawler,
                        Card::Millstone,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .graveyard(P0, &[Card::SolRing, Card::Millstone])
                .hand(P0, &[Card::Shatter])
                .interaction(&[Card::Millstone, Card::Shatter, Card::SolRing])
                .actions(&[
                    ME.casts(Card::Shatter),
                    ME.targets(Card::Millstone),
                    Resolve,
                    Resolve,
                    ME.has(Zone::Hand, Card::SolRing, 1),
                    ME.has(Zone::Graveyard, Card::Millstone, 2),
                ]),
        ];
}
