// Generated from the card store by `just card header`: notes go below the end marker.
//! Due Diligence {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, target creature you control other than enchanted creature gets +2/+2 and
//! gains vigilance until end of turn.
//! Enchanted creature gets +2/+2 and has vigilance.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DueDiligence
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Not(&Filter::OneOf(&Objects::AttachedTo)),
                ]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::VIGILANCE),
                ],
                Duration::EndOfTurn,
            )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DILIGENCE: &str = Card::DueDiligence;
    const BEARS: &str = Card::BalduvianBears;
    const GIANT: &str = Card::HillGiant;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Due Diligence's trigger can't target the enchanted creature")
                .battlefield(
                    P0,
                    &[
                        BEARS,
                        GIANT,
                        Card::PearledUnicorn,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .hand(P0, &[DILIGENCE])
                .actions(&[
                    ME.casts(DILIGENCE),
                    ME.targets(BEARS),
                    Resolve,
                    ME.deciding(DecisionKind::Target, 2),
                    ME.targets(GIANT),
                    Resolve,
                    ME.pt(BEARS, 4, 4),
                ]),
        ];
}
