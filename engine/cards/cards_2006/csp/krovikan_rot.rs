// Generated from the card store by `just card header`: notes go below the end marker.
//! Krovikan Rot {2}{B}
//! Instant
//!
//! Destroy target creature with power 2 or less.
//! Recover {1}{B}{B} (When a creature is put into your graveyard from the battlefield, you may pay
//! {1}{B}{B}. If you do, return this card from your graveyard to your hand. Otherwise, exile this
//! card.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrovikanRot
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(2)]),
            ))
            .effect(&destroy(target())),
        Ability::recover(Cost::mana(mana("{1}{B}{B}"))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ROT: &str = Card::KrovikanRot;
    const BEARS: &str = Card::GrizzlyBears;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("its recover does not see the creature it destroys")
            .battlefield(P0, &[BEARS, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[ROT])
            .actions(&[
                ME.casts(ROT),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, ROT, 1),
            ]),
        Scenario::new("of two creatures dying together only the first trigger asks")
            .interaction(&[Card::Pyroclasm])
            .battlefield(
                P0,
                &[
                    BEARS,
                    BEARS,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[Card::Pyroclasm])
            .graveyard(P0, &[ROT])
            .actions(&[
                ME.casts(Card::Pyroclasm),
                Resolve,
                stack(2),
                Resolve,
                ME.yes(),
                ME.has(Zone::Hand, ROT, 1),
                Resolve,
                stack(0),
                ME.has(Zone::Hand, ROT, 1),
            ]),
        Scenario::new("an opponent's creature does not trigger it")
            .interaction(&[BOLT])
            .battlefield(P0, &[Card::Mountain])
            .battlefield(P1, &[BEARS])
            .hand(P0, &[BOLT])
            .graveyard(P0, &[ROT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(BEARS),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, ROT, 1),
            ]),
    ];
}
