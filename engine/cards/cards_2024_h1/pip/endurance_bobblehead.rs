// Generated from the card store by `just card header`: notes go below the end marker.
//! Endurance Bobblehead {3}
//! Artifact — Bobblehead
//!
//! {T}: Add one mana of any color.
//! {3}, {T}: Up to X target creatures you control get +1/+0 and gain indestructible until end of
//! turn, where X is the number of Bobbleheads you control as you activate this ability. Activate
//! only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BOBBLEHEADS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Bobblehead),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::EnduranceBobblehead
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::up_to_amount(
                &BOBBLEHEADS,
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ENDURANCE: &str = Card::EnduranceBobblehead;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Endurance Bobblehead gives up to one creature indestructible")
                .battlefield(
                    P0,
                    &[
                        ENDURANCE,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        BEARS,
                    ],
                )
                .hand(P0, &[Card::LightningBolt])
                .interaction(&[Card::LightningBolt])
                .actions(&[
                    ME.activates(ENDURANCE, 1),
                    ME.deciding(DecisionKind::TargetCount, 2),
                    ME.target_count(1),
                    Resolve,
                    ME.casts(Card::LightningBolt),
                    ME.targets(BEARS),
                    Resolve,
                    ME.controls(BEARS, 1),
                ]),
        ];
}
