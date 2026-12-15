// Generated from the card store by `just card header`: notes go below the end marker.
//! Path of Peril {1}{B}{B}
//! Sorcery
//!
//! Cleave {4}{W}{B} (You may cast this spell for its cleave cost. If you do, remove the words in
//! square brackets.)
//! Destroy all creatures [with mana value 2 or less].
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PathOfPeril
    .abilities(&[
        Ability::spell().effect(&destroy(permanents(Filter::All(&[
            creature(),
            mana_value_at_most(2),
        ])))),
        Ability::spell().effect(&destroy(permanents(creature()))),
    ])
    .casting(&[CastingOption::cleave(mana("{4}{W}{B}"), 1)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PATH: &str = Card::PathOfPeril;
    const SMALL: &str = Prop::Vanilla;
    const LARGE: &str = Card::HollowhengeBeast;

    const BOARD: Scenario = Scenario::setup()
        .interaction(&[LARGE])
        .hand(P0, &[PATH])
        .battlefield(P1, &[SMALL, Prop::Flier, LARGE]);

    const CLEAVE_LANDS: &[&str] = &[
        Card::Plains,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        BOARD
            .titled("Path of Peril for its mana cost destroys creatures of mana value two or less")
            .battlefield(P0, &[Card::Swamp; 3])
            .actions(&[
                ME.casts(PATH),
                Resolve,
                THEM.has(Zone::Graveyard, SMALL, 1),
                THEM.controls(Prop::Flier, 1),
                THEM.controls(LARGE, 1),
            ]),
        BOARD
            .titled("Cleaved Path of Peril destroys all creatures")
            .battlefield(P0, CLEAVE_LANDS)
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: PATH,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Resolve,
                THEM.has(Zone::Graveyard, SMALL, 1),
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
                THEM.has(Zone::Graveyard, LARGE, 1),
            ]),
        BOARD
            .titled("Casting Path of Peril for free retains the mana value limit")
            .interaction(&[LARGE, Card::Omniscience])
            .battlefield(
                P0,
                &[
                    Card::Omniscience,
                    Card::Plains,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .actions(&[
                // With enough mana for both paid costs, the only other choices are the free
                // cast and passing. There is no cast that pays both alternative costs.
                ME.deciding(DecisionKind::Priority, 4),
                Action::Cast {
                    player: P0,
                    card: PATH,
                    face: FaceIx::FRONT,
                    costs: Castings::FREE,
                },
                Resolve,
                ME.tapped(Card::Plains, 0),
                ME.tapped(Card::Swamp, 0),
                THEM.has(Zone::Graveyard, SMALL, 1),
                THEM.controls(LARGE, 1),
            ]),
    ];
}
