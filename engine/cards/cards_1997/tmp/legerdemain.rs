// Generated from the card store by `just card header`: notes go below the end marker.
//! Legerdemain {2}{U}{U}
//! Sorcery
//!
//! Exchange control of target artifact or creature and another target permanent that shares one of
//! those types with it. (This effect lasts indefinitely.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Artifact or creature", which "those types" names again.
const THOSE: Types = Types::ARTIFACT.union(Types::CREATURE);

pub static CARD: CardDef = Printed::Legerdemain
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::Types(THOSE)),
            TargetSpec::permanent(Filter::Any).sharing_one_of(0, THOSE),
        ])
        .effect(&exchange_control(target(), nth_target(1)))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::Legerdemain;
    const ELK: &str = Prop::Vanilla;
    const BEARS: &str = Prop::GreenCreature;
    const LANDS: [&str; 4] = [Card::Island, Card::Island, Card::Island, Card::Island];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Legerdemain exchanges control of two creatures")
            .hand(P0, &[SPELL])
            .battlefield(
                P0,
                &[BEARS, Prop::Flier, LANDS[0], LANDS[1], LANDS[2], LANDS[3]],
            )
            .battlefield(P1, &[ELK])
            .actions(&[
                ME.casts(SPELL),
                ME.targets(ELK),
                ME.targets(BEARS),
                Resolve,
                ME.controls(ELK, 1),
                THEM.controls(BEARS, 1),
            ]),
        Scenario::new("Nothing changes hands once one of the two has left")
            .interaction(&[Card::Unsummon])
            .hand(P0, &[SPELL])
            .battlefield(
                P0,
                &[BEARS, Prop::Flier, LANDS[0], LANDS[1], LANDS[2], LANDS[3]],
            )
            .hand(P1, &[Card::Unsummon])
            .battlefield(P1, &[ELK, Card::Island])
            .actions(&[
                ME.casts(SPELL),
                ME.targets(ELK),
                ME.targets(BEARS),
                THEM.casts(Card::Unsummon),
                THEM.targets(ELK),
                stack(1),
                Resolve,
                ME.controls(BEARS, 1),
                THEM.has(Zone::Hand, ELK, 1),
            ]),
        // Only "artifact or creature" counts, so two lands share nothing even where one of
        // them is an artifact.
        Scenario::new("An artifact land is not exchanged for a land")
            .interaction(&[Card::SeatOfTheSynod])
            .hand(P0, &[SPELL])
            .battlefield(
                P0,
                &[Card::SeatOfTheSynod, LANDS[0], LANDS[1], LANDS[2], LANDS[3]],
            )
            .battlefield(P1, &[Card::Plains, Card::Ornithopter])
            .actions(&[
                ME.casts(SPELL),
                ME.targets(Card::SeatOfTheSynod),
                Resolve,
                ME.controls(Card::Ornithopter, 1),
                THEM.controls(Card::SeatOfTheSynod, 1),
                THEM.controls(Card::Plains, 1),
            ]),
    ];
}
