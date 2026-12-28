// Generated from the card store by `just card header`: notes go below the end marker.
//! Brightflame {X}{R}{R}{W}{W}
//! Sorcery
//!
//! Radiance — Brightflame deals X damage to target creature and each other creature that shares a
//! color with it. You gain life equal to the damage dealt this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RADIANCE: Objects = Objects::And(
    &target(),
    &permanents(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::SharesColorWithObjects(&target()),
    ])),
);

pub static CARD: CardDef = Printed::Brightflame
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(RADIANCE),
                amount: Amount::X,
            },
            Effect::GainLife {
                player: Players::You,
                amount: Amount::ThatMany,
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .flavor_words(&[FlavorWord::new(0, "Radiance")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Lethal damage counts in full: 2 damage to each of three creatures is 6 life.
        Scenario::new("Brightflame gains life equal to all the damage it dealt")
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::SavannahLions,
                ],
            )
            .battlefield(
                P1,
                &[Card::Watchwolf, Card::GrizzlyBears, Card::RagingGoblin],
            )
            .hand(P0, &[Card::Brightflame])
            .actions(&[
                ME.casts(Card::Brightflame),
                ME.x(2),
                ME.targets(Card::Watchwolf),
                Resolve,
                ME.life(26),
                THEM.controls(Card::RagingGoblin, 1),
            ]),
    ];
}
