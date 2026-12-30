// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunforger {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +4/+0.
//! {R}{W}, Unattach this Equipment: Search your library for a red or white instant card with mana
//! value 4 or less and cast that card without paying its mana cost. Then shuffle.
//! Equip {3}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Sunforger
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(4, 0)],
        }),
        Ability::activated(Cost::of(
            mana("{R}{W}"),
            &[CostPart::This(CostAction::Unattach)],
        ))
        .effect(&sequence(&[
            search(
                you(),
                Filter::All(&[
                    Filter::AnyOf(&[Filter::Colors(Colors::RED), Filter::Colors(Colors::WHITE)]),
                    Filter::Types(Types::INSTANT),
                    mana_value_at_most(4),
                ]),
                Found::KeepWithoutShuffle,
            ),
            may_cast_on(
                you(),
                those(),
                &const {
                    CastTerms::FREE.spells(
                        const {
                            &Filter::All(&[
                                Filter::AnyOf(&[
                                    Filter::Colors(Colors::RED),
                                    Filter::Colors(Colors::WHITE),
                                ]),
                                Filter::Types(Types::INSTANT),
                                mana_value_at_most(4),
                            ])
                        },
                    )
                },
            ),
            shuffle(you()),
        ])),
        Ability::equip(mana("{3}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SUNFORGER: &str = Card::Sunforger;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Sunforger finds a red instant in the library and casts it")
                .interaction(&[BOLT])
                .battlefield(
                    P0,
                    &[
                        SUNFORGER,
                        Prop::Vanilla,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Plains,
                    ],
                )
                .library(P0, &[Card::Island, BOLT, Card::Island])
                .actions(&[
                    ME.activates(SUNFORGER, 2),
                    Resolve,
                    ME.activates(SUNFORGER, 1),
                    Resolve,
                    ME.picks_up_to(BOLT),
                    ME.chooses(DecisionKind::CastOffer, BOLT),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(17),
                ]),
        ];
}
