// Generated from the card store by `just card header`: notes go below the end marker.
//! Coral Helm {3}
//! Artifact
//!
//! {3}, Discard a card at random: Target creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoralHelm
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::discard_at_random(1)]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HELM: &str = Card::CoralHelm;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Coral Helm discards a card at random to give a creature +2/+2")
                .battlefield(
                    P0,
                    &[
                        HELM,
                        Prop::Vanilla,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .battlefield(P1, &[Prop::Flier])
                .hand(P0, &[Card::Island])
                .actions(&[
                    ME.activates(HELM, 0),
                    ME.targets(Prop::Vanilla),
                    ME.has(Zone::Graveyard, Card::Island, 1),
                    Resolve,
                    ME.pt(Prop::Vanilla, 4, 3),
                ]),
        ];
}
