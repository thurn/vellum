// Generated from the card store by `just card header`: notes go below the end marker.
//! Turn {2}{U}
//! Instant
//!
//! Until end of turn, target creature loses all abilities and becomes a red Weird with base power
//! and toughness 0/1.
//! Fuse (You may cast one or both halves of this card from your hand.)
//!
//! Burn {1}{R}
//! Instant
//!
//! Burn deals 2 damage to any target.
//! Fuse (You may cast one or both halves of this card from your hand.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = card_with_shape(
    Card::TurnBurn,
    PrintedShape::Turn,
    &[
        Printed::Turn.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &modify(
                target(),
                &[
                    Modification::LoseAllAbilities,
                    Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(1)),
                    Modification::SetColors(Colors::RED),
                    Modification::SetSubtype(Subtype::Weird),
                ],
                Duration::EndOfTurn,
            ),
        )]),
        Printed::Burn.abilities(&[Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2))]),
        Face::fused(
            Card::TurnBurn,
            &Printed::Turn.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
                &modify(
                    target(),
                    &[
                        Modification::LoseAllAbilities,
                        Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(1)),
                        Modification::SetColors(Colors::RED),
                        Modification::SetSubtype(Subtype::Weird),
                    ],
                    Duration::EndOfTurn,
                ),
            )]),
            &Printed::Burn.abilities(&[Ability::spell()
                .target(&TargetSpec::any_target())
                .effect(&deal_damage_to_any_target(2))]),
            &[Ability::spell()
                .targeting(&[TargetSpec::creature(), TargetSpec::any_target()])
                .effect(&sequence(&[
                    modify(
                        target(),
                        &[
                            Modification::LoseAllAbilities,
                            Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(1)),
                            Modification::SetColors(Colors::RED),
                            Modification::SetSubtype(Subtype::Weird),
                        ],
                        Duration::EndOfTurn,
                    ),
                    Effect::DealDamage {
                        to: Recipients::target(SpecIx::new(1)),
                        amount: Amount::Fixed(2),
                    },
                ]))],
        ),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TURN: &str = Card::TurnBurn;
    const SHATTER: &str = Card::Shatter;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("an artifact creature that Turn makes a Weird is still an artifact")
                .interaction(&[SHATTER])
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .battlefield(P1, &[Prop::ColorlessCreature])
                .hand(P0, &[TURN, SHATTER])
                .actions(&[
                    ME.casts(TURN),
                    Resolve,
                    ME.casts(SHATTER),
                    Resolve,
                    THEM.has(Zone::Graveyard, Prop::ColorlessCreature, 1),
                ]),
        ];
}
