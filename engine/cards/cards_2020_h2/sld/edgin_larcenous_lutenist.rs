// Generated from the card store by `just card header`: notes go below the end marker.
//! Edgin, Larcenous Lutenist {1}{U}{R}
//! Legendary Creature — Human Bard, 3/3
//!
//! Each nonland card in your hand without foretell has foretell. Its foretell cost is equal to its
//! mana cost reduced by {2}. (During your turn, you may pay {2} and exile it from your hand face
//! down. Cast it on a later turn for its foretell cost.)
//! Whenever you cast your second spell each turn, goad target creature an opponent controls.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EdginLarcenousLutenist
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                nonland(),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Hand),
                Filter::Not(&Filter::HasForetell),
            ])),
            condition: None,
            modifications: &[Modification::grant_to_cards(0)],
        }),
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
        )
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&goad(target())),
    ])
    .grants(&[Ability::foretell_for_less()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EDGIN: &str = Card::EdginLarcenousLutenist;
    const BOLT: &str = Card::LightningBolt;
    /// {3}{W}, with no foretell of its own, so it is given foretell for {1}{W}.
    const GIVEN: &str = Prop::Shielded;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a card foretold with a given foretell is still cast after Edgin dies")
            .interaction(&[BOLT])
            .hand(P0, &[GIVEN, BOLT])
            .battlefield(
                P0,
                &[
                    EDGIN,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Mountain,
                ],
            )
            .library(P0, &[Card::Island; 10])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                ME.activates_given(GIVEN, 0),
                ME.has(Zone::Exile, GIVEN, 1),
                ME.passes(),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(BOLT),
                ME.targets(EDGIN),
                Resolve,
                ME.controls(EDGIN, 0),
                Action::Cast {
                    player: P0,
                    card: GIVEN,
                    face: FaceIx::FRONT,
                    costs: Castings::NONE.with_keyed(3),
                },
                Resolve,
                ME.controls(GIVEN, 1),
            ]),
        Scenario::new("your second spell of a turn goads a creature of an opponent")
            .interaction(&[BOLT])
            .hand(P0, &[BOLT, BOLT])
            .battlefield(P0, &[EDGIN, Card::Mountain, Card::Mountain])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                THEM.life(14),
            ]),
    ];
}
