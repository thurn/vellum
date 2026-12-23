// Generated from the card store by `just card header`: notes go below the end marker.
//! Inner Demons Gangsters {3}{B}
//! Creature — Human Rogue Villain, 3/4
//!
//! Discard a card: This creature gets +1/+0 and gains menace until end of turn. Activate only as a
//! sorcery. (It can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (no-oracle, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InnerDemonsGangsters
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
            .as_a_sorcery()
            .effect(&modify(
                this(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::MENACE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GANGSTERS: &str = Card::InnerDemonsGangsters;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Inner Demons Gangsters grows once for each card discarded")
                .battlefield(P0, &[GANGSTERS])
                .hand(P0, &[Card::Swamp, Card::Island])
                .actions(&[
                    ME.activates(GANGSTERS, 0),
                    ME.picks(Card::Swamp),
                    Resolve,
                    ME.pt(GANGSTERS, 4, 4),
                    ME.activates(GANGSTERS, 0),
                    Resolve,
                    ME.pt(GANGSTERS, 5, 4),
                    ME.can_activate(GANGSTERS, false),
                ]),
        ];
}
