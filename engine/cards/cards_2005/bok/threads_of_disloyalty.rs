// Generated from the card store by `just card header`: notes go below the end marker.
//! Threads of Disloyalty {1}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature with mana value 2 or less
//! You control enchanted creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThreadsOfDisloyalty
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            mana_value_at_most(2),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::Control],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Strangleroot Geist stolen by Threads of Disloyalty undies back to its owner",
    )
    .interaction(&[Card::StranglerootGeist, Card::LightningBolt])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[Card::Mountain, Card::Forest, Card::Forest])
    .hand(P0, &[Card::StranglerootGeist, Card::LightningBolt])
    .library(P0, &[Card::Island; 20])
    .battlefield(P1, &[Card::Island, Card::Island, Card::Island])
    .hand(P1, &[Card::ThreadsOfDisloyalty])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::cast(P0, Card::StranglerootGeist),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::cast(P1, Card::ThreadsOfDisloyalty),
        Action::pass(P0),
        Action::pass(P1),
        Action::pass(P0),
        Action::pass(P0),
        Action::answer(P1, DecisionKind::Attacker, Pick::Done),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P1),
        Action::cast(P0, Card::LightningBolt),
        Action::choose(P0, DecisionKind::Target, Card::StranglerootGeist),
        Action::pass(P1),
        Action::AdvanceTo {
            turn: 2,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Graveyard,
            card: Some(Card::ThreadsOfDisloyalty),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some(Card::LightningBolt),
            count: 1,
        }),
        Action::assert(Assertion::Controls {
            player: P1,
            card: Card::StranglerootGeist,
            count: 0,
        }),
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::StranglerootGeist,
            count: 1,
        }),
        Action::assert(Assertion::Counters {
            player: P0,
            card: Card::StranglerootGeist,
            kind: CounterKind::PlusOne,
            count: 1,
        }),
        Action::assert(Assertion::Pt {
            player: P0,
            card: Card::StranglerootGeist,
            token: false,
            power: 3,
            toughness: 2,
        }),
    ])];
}
