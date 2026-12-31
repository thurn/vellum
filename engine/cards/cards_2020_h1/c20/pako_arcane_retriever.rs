// Generated from the card store by `just card header`: notes go below the end marker.
//! Pako, Arcane Retriever {3}{R}{G}
//! Legendary Creature — Elemental Dog, 3/3
//!
//! Partner with Haldan, Avid Arcanist
//! Haste
//! Whenever Pako attacks, exile the top card of each player's library and put a fetch counter on
//! each of them. Put a +1/+1 counter on Pako for each noncreature card exiled this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXILED: Objects = those();
static NONCREATURES: Objects = matching(&EXILED, Filter::Not(&Filter::Types(Types::CREATURE)));

pub static CARD: CardDef = Printed::PakoArcaneRetriever
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Haldan, Avid Arcanist")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Haldan, Avid Arcanist"),
        )),
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            exile(top_of_library(&Players::EachPlayer, 1)),
            add_counters(those(), CounterKind::Fetch, 1),
            Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Count(&NONCREATURES),
            },
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Pako exiles a card from each library and Haldan's controller may cast both",
    )
    .interaction(&[
        Card::CallOfTheConclave,
        Card::HaldanAvidArcanist,
        Card::LightningBolt,
    ])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(
        P0,
        &[
            Card::Forest,
            Card::Forest,
            Card::Forest,
            Card::Plains,
            Card::Plains,
            Card::Plains,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::Mountain,
            Card::HaldanAvidArcanist,
            Card::PakoArcaneRetriever,
        ],
    )
    .library(
        P0,
        &[
            Card::LightningBolt,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
        ],
    )
    .library(
        P1,
        &[
            Card::CallOfTheConclave,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
        ],
    )
    .actions(&[
        Action::choose(P0, DecisionKind::Attacker, Card::PakoArcaneRetriever),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::cast(P0, Card::LightningBolt),
        Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
        Action::cast(P0, Card::CallOfTheConclave),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Life {
            player: P0,
            life: 20,
        }),
        Action::assert(Assertion::Life {
            player: P1,
            life: 12,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some(Card::LightningBolt),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some(Card::CallOfTheConclave),
            count: 1,
        }),
    ])];
}
