// Generated from the card store by `just card header`: notes go below the end marker.
//! Supplant Form {4}{U}{U}
//! Instant
//!
//! Return target creature to its owner's hand. You create a token that's a copy of that creature.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SupplantForm
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            return_to_hand(target()),
            create_copy(you(), target()),
        ]))])
    .wordings(&[Wording::of(0)
        .says_you_at(&[1])
        .joined(&[Join::Stop])
        .refers(&[
            (0, Reference::It),
            (1, Reference::That(ReferenceNoun::Creature)),
        ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FORM: &str = Card::SupplantForm;
    const GIANT: &str = Card::HillGiant;
    const ISLANDS: [&str; 6] = [Card::Island; 6];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Supplant Form returns a creature and copies it")
            .interaction(&[GIANT])
            .battlefield(P0, &ISLANDS)
            .hand(P0, &[FORM])
            .battlefield(P1, &[GIANT])
            .actions(&[
                ME.casts(FORM),
                Resolve,
                THEM.has(Zone::Hand, GIANT, 1),
                THEM.controls(GIANT, 0),
                ME.controls(GIANT, 1),
                ME.token_pt(GIANT, 3, 3),
            ]),
        Scenario::new("Supplant Form copies a token that ceases to exist")
            .interaction(&[Card::RaiseTheAlarm])
            .battlefield(P0, &ISLANDS)
            .hand(P0, &[FORM])
            .permanents(P1, &[Permanent::token("Soldier Token")])
            .hand(P1, &[Card::RaiseTheAlarm])
            .actions(&[
                ME.casts(FORM),
                Resolve,
                THEM.controls("Soldier Token", 0),
                ME.controls("Soldier Token", 1),
                ME.token_pt("Soldier Token", 1, 1),
            ]),
        Scenario::new("Supplant Form of a face-down creature makes a nameless 2/2")
            .interaction(&[GIANT])
            .battlefield(P0, &ISLANDS)
            .hand(P0, &[FORM])
            .permanents(P1, &[Permanent::new(GIANT).face_down()])
            .actions(&[
                ME.casts(FORM),
                Resolve,
                THEM.has(Zone::Hand, GIANT, 1),
                ME.controls(GIANT, 0),
                ME.token_pt("", 2, 2),
            ]),
        Scenario::new("Supplant Form of a copy makes what the copy was")
            .interaction(&[GIANT, Card::Clone, Card::DiabolicEdict])
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[FORM, Card::Clone, Card::DiabolicEdict])
            .battlefield(P1, &[GIANT])
            .actions(&[
                ME.casts(Card::Clone),
                Resolve,
                ME.picks_up_to(GIANT),
                ME.casts(Card::DiabolicEdict),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(FORM),
                Resolve,
                ME.has(Zone::Hand, Card::Clone, 1),
                ME.controls(GIANT, 1),
                ME.token_pt(GIANT, 3, 3),
            ]),
    ];
}
