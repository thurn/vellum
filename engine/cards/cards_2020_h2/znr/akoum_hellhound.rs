// Generated from the card store by `just card header`: notes go below the end marker.
//! Akoum Hellhound {R}
//! Creature — Elemental Dog, 0/1
//!
//! Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AkoumHellhound
    .abilities(&[Ability::triggered(&TRIGGER_0).landfall().effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HELLHOUND: &str = Card::AkoumHellhound;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Akoum Hellhound triggers for each of two lands entering together")
                .interaction(&[Card::VastwoodSurge, Card::LightningBolt])
                .hand(P0, &[Card::VastwoodSurge, Card::LightningBolt])
                .battlefield(
                    P0,
                    &[
                        HELLHOUND,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Forest,
                        Card::Mountain,
                    ],
                )
                .library(P0, &[Card::Swamp, Card::Plains, Card::Island])
                .library(P1, &[Card::Plains])
                .actions(&[
                    ME.casts(Card::VastwoodSurge),
                    Resolve,
                    ME.picks_up_to(Card::Swamp),
                    ME.picks_up_to(Card::Plains),
                    ME.chooses(DecisionKind::TriggerOrder, HELLHOUND),
                    // Bolt could be cast, so the triggers wait on the stack.
                    stack(2),
                    Resolve,
                    ME.pt(HELLHOUND, 2, 3),
                    Resolve,
                    ME.pt(HELLHOUND, 4, 5),
                ]),
        ];
}
