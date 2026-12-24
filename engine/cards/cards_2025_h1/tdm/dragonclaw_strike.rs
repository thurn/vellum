// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonclaw Strike {2/G}{2/U}{2/R}
//! Sorcery
//!
//! Double the power and toughness of target creature you control until end of turn. Then it fights
//! up to one target creature an opponent controls. (Each deals damage equal to its power to the
//! other.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonclawStrike
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[creature(), yours()])),
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
            ),
        ])
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::MultiplyPt {
                    factor: 2,
                    power: true,
                    toughness: true,
                }],
                Duration::EndOfTurn,
            ),
            fight(target(), nth_target(1)),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STRIKE: &str = Card::DragonclawStrike;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Dragonclaw Strike doubles a creature before it fights")
                .battlefield(
                    P0,
                    &[
                        Prop::GreenCreature,
                        Card::Forest,
                        Card::Island,
                        Card::Mountain,
                    ],
                )
                .battlefield(P1, &[Prop::GreenWhiteCreature])
                .hand(P0, &[STRIKE])
                .actions(&[
                    ME.casts(STRIKE),
                    ME.target_count(1),
                    Resolve,
                    ME.pt(Prop::GreenCreature, 4, 4),
                    THEM.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
                    THEM.controls(Prop::GreenWhiteCreature, 0),
                ]),
        ];
}
