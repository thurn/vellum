// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyromancer's Gauntlet {5}
//! Artifact
//!
//! If a red instant or sorcery spell you control or a red planeswalker you control would deal
//! damage to a permanent or player, it deals that much damage plus 2 to that permanent or player
//! instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static RED_SPELL_OR_WALKER: Filter = Filter::AnyOf(&[
    Filter::All(&[
        Filter::Colors(Colors::RED),
        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        Filter::InZone(Zone::Stack),
        Filter::Whose(&Players::You),
    ]),
    Filter::All(&[
        Filter::Colors(Colors::RED),
        Filter::Types(Types::PLANESWALKER),
        Filter::Whose(&Players::You),
    ]),
]);

pub static CARD: CardDef = Printed::PyromancersGauntlet
    .abilities(&[Ability::replacing(&damage_plus(
        &DamageMatch {
            source: RED_SPELL_OR_WALKER,
            to: None,
            combat: None,
        },
        2,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Pyromancer's Gauntlet adds 2 damage to a Lightning Bolt")
                .interaction(&[Card::LightningBolt])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[Card::Mountain, Card::Mountain, Card::PyromancersGauntlet],
                )
                .hand(P0, &[Card::LightningBolt, Card::LightningBolt])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &[Card::PillarfieldOx])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::cast(P0, Card::LightningBolt),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::cast(P0, Card::LightningBolt),
                    Action::choose(P0, DecisionKind::Target, Card::PillarfieldOx),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 15,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::LightningBolt),
                        count: 2,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Graveyard,
                        card: Some(Card::PillarfieldOx),
                        count: 1,
                    }),
                ]),
        ];
}
