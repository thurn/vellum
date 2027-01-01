// Generated from the card store by `just card header`: notes go below the end marker.
//! Bronze Cudgels {1}
//! Artifact — Equipment
//!
//! {2}: Until end of turn, equipped creature gets +X/+0, where X is the number of times this
//! ability has resolved this turn.
//! Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BronzeCudgels
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::plus_pt_by(
                &Amount::TimesResolvedThisTurn,
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        )),
        Ability::equip(mana("{1}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CUDGELS: &str = Card::BronzeCudgels;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Bronze Cudgels' ability keeps counting once the Cudgels has left")
            .interaction(&[Card::Disenchant])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    CUDGELS,
                    Prop::Vanilla,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P1, &[Card::Disenchant])
            .battlefield(P1, &[Card::Plains; 2])
            .actions(&[
                ME.activates(CUDGELS, 1),
                Resolve,
                ME.activates(CUDGELS, 0),
                ME.activates(CUDGELS, 0),
                ME.activates(CUDGELS, 0),
                Resolve,
                ME.pt(Prop::Vanilla, 3, 1),
                ME.passes(),
                THEM.casts(Card::Disenchant),
                Resolve,
                ME.has(Zone::Graveyard, CUDGELS, 1),
                // Nobody can respond, so the other two resolve together: +2/+0, then +3/+0.
                Resolve,
                ME.pt(Prop::Vanilla, 8, 1),
            ]),
        Scenario::new("Bronze Cudgels' ability counts a resolution from before it was activated")
            .interaction(&[Card::Disenchant])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    CUDGELS,
                    Prop::Vanilla,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P1, &[Card::Disenchant])
            .battlefield(P1, &[Card::Plains; 2])
            .actions(&[
                ME.activates(CUDGELS, 1),
                Resolve,
                ME.activates(CUDGELS, 0),
                Resolve,
                ME.pt(Prop::Vanilla, 3, 1),
                ME.activates(CUDGELS, 0),
                THEM.casts(Card::Disenchant),
                Resolve,
                ME.pt(Prop::Vanilla, 5, 1),
            ]),
    ];
}
