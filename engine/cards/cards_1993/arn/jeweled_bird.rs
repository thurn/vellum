// Generated from the card store by `just card header`: notes go below the end marker.
//! Jeweled Bird {1}
//! Artifact
//!
//! Remove this card from your deck before playing if you're not playing for ante.
//! {T}: Ante this artifact. If you do, put all other cards you own from the ante into your
//! graveyard, then draw a card.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeweledBird
    .abilities(&[
        Ability::ONLY_FOR_ANTE,
        Ability::activated(Cost::of_parts(&[CostPart::TAP])).effect(&sequence(&[
            Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::Ante(this()))),
            if_then(
                Condition::Did,
                &sequence(&[
                    Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::ReturnFromAnte {
                        except: Objects::Those,
                    })),
                    draw(you(), 1),
                ]),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The Bird replaces every card you had in the ante")
            .battlefield(P0, &[Card::JeweledBird])
            .ante(P0, &[Card::Plains, Card::Island])
            .ante(P1, &[Card::Mountain])
            .library(P0, &[Card::Forest])
            .actions(&[
                ME.activates(Card::JeweledBird, 1),
                Resolve,
                ME.has(Zone::Ante, Card::JeweledBird, 1),
                ME.has(Zone::Ante, Card::Plains, 0),
                ME.has(Zone::Graveyard, Card::Plains, 1),
                ME.has(Zone::Graveyard, Card::Island, 1),
                THEM.has(Zone::Ante, Card::Mountain, 1),
                ME.has(Zone::Hand, Card::Forest, 1),
            ]),
        Scenario::new("A controller who does not own the Bird can't ante it")
            .interaction(&[Card::StealArtifact])
            .battlefield(P0, &[Card::Island; 4])
            .hand(P0, &[Card::StealArtifact])
            .battlefield(P1, &[Card::JeweledBird])
            .ante(P0, &[Card::Plains])
            .library(P0, &[Card::Forest])
            .actions(&[
                ME.casts(Card::StealArtifact),
                ME.targets(Card::JeweledBird),
                Resolve,
                ME.activates(Card::JeweledBird, 1),
                Resolve,
                ME.controls(Card::JeweledBird, 1),
                ME.has(Zone::Ante, Card::Plains, 1),
                ME.has_cards(Zone::Hand, 0),
            ]),
    ];
}
