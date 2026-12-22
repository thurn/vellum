// Generated from the card store by `just card header`: notes go below the end marker.
//! Insidious Fungus {G}
//! Creature — Fungus, 1/2
//!
//! {2}, Sacrifice this creature: Choose one —
//! • Destroy target artifact.
//! • Destroy target enchantment.
//! • Draw a card. Then you may put a land card from your hand onto the battlefield tapped.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LAND_FROM_HAND: PutOnto = PutOnto {
    objects: those(),
    under: None,
    tapped: true,
    linked: false,
    attacking: None,
    counters: None,
};

pub static CARD: CardDef = Printed::InsidiousFungus
    .abilities(&[Ability::activated_modal(
        Cost::of(mana("{2}"), &[CostPart::SACRIFICE]),
        &Modal {
            tiered: false,
            choose: ModeCount::ONE,
            repeat: false,
            extra: None,
            modes: &[
                Mode::new(
                    &destroy(target()),
                    &[TargetSpec::permanent(Filter::Types(Types::ARTIFACT))],
                ),
                Mode::new(
                    &destroy(target()),
                    &[TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT))],
                ),
                Mode::new(
                    &sequence(&[
                        draw(you(), 1),
                        may_choose(
                            you(),
                            cards_in(Zone::Hand, &you(), land()),
                            Prompt::new(Purpose::Look)
                                .most(1)
                                .places(Place::Battlefield, Place::None),
                        ),
                        put_onto_battlefield(&LAND_FROM_HAND),
                    ]),
                    &[],
                ),
            ],
            spree: false,
        },
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FUNGUS: &str = Card::InsidiousFungus;

    const fn mode(n: u8) -> Action {
        ME.answers(DecisionKind::Mode, Pick::Number { n: n as u64 })
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Insidious Fungus draws and puts the drawn land onto the battlefield tapped")
            .battlefield(P0, &[FUNGUS, Card::Forest, Card::Forest])
            .library(P0, &[Card::Plains, Card::Island])
            .actions(&[
                // With no artifact or enchantment to target, the third mode is the only one.
                ME.activates(FUNGUS, 0),
                ME.yes(),
                ME.controls(Card::Plains, 1),
                ME.tapped(Card::Plains, 1),
                ME.has(Zone::Graveyard, FUNGUS, 1),
            ]),
        Scenario::new("Insidious Fungus destroys an artifact")
            .battlefield(P0, &[FUNGUS, Card::Forest, Card::Forest])
            .battlefield(P1, &[Prop::Artifact])
            .actions(&[
                ME.activates(FUNGUS, 0),
                mode(0),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Artifact, 1),
            ]),
    ];
}
