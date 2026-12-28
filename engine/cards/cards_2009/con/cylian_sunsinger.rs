// Generated from the card store by `just card header`: notes go below the end marker.
//! Cylian Sunsinger {1}{G}
//! Creature — Elf Shaman, 2/2
//!
//! {R}{G}{W}: This creature and each other creature with the same name as it get +3/+3 until end of
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NAMESAKES: Objects = Objects::Other(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::SameNameAs(&Objects::This),
])));

pub static CARD: CardDef = Printed::CylianSunsinger
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}{G}{W}"), &[])).effect(&sequence(&[
            modify(
                Objects::This,
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ),
            modify(
                NAMESAKES,
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Its name is read as it last was on the battlefield (see CR 608.2h).
        Scenario::new("A Cylian Sunsinger that has left still pumps its namesakes")
            .interaction(&[Card::DiabolicEdict])
            .battlefield(
                P0,
                &[
                    Card::CylianSunsinger,
                    Card::Mountain,
                    Card::Forest,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Card::CylianSunsinger, Card::Swamp, Card::Swamp])
            .hand(P1, &[Card::DiabolicEdict])
            .actions(&[
                ME.activates(Card::CylianSunsinger, 0),
                THEM.casts(Card::DiabolicEdict),
                THEM.targets_player(ME),
                Resolve,
                ME.has(Zone::Graveyard, Card::CylianSunsinger, 1),
                THEM.pt(Card::CylianSunsinger, 5, 5),
            ]),
    ];
}
