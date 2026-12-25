// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Pyrulea {G}{U}
//! Battle — Siege, defense 4
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, scry 3, then reveal the top card of your library. If it's a land or
//! double-faced card, draw a card.
//!
//! Gargantuan Slabhorn
//! Creature — Beast, 4/4
//!
//! Trample, ward {2}
//! Other transformed permanents you control have trample and ward {2}.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfPyrulea,
    PrintedShape::InvasionOfPyrulea,
    &[
        Printed::InvasionOfPyrulea
            .abilities(&[
                Ability::siege(),
                when_enters(&sequence(&[
                    scry(you(), 3),
                    reveal(top_of_library(&you(), 1)),
                    if_then(
                        Condition::Is(
                            those(),
                            Filter::AnyOf(&[Filter::Types(Types::LAND), Filter::DoubleFaced]),
                        ),
                        &draw(you(), 1),
                    ),
                ])),
            ])
            .wordings(&[Wording::of(1)
                .joined(&[Join::Then, Join::Stop])
                .refers(&[(0, Reference::It)])]),
        Printed::GargantuanSlabhorn
            .keywords(Keywords::TRAMPLE)
            .abilities(&[
                Ability::ward(Cost::mana(mana("{2}"))),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::Other(&permanents(Filter::All(&[
                        Filter::Transformed,
                        Filter::Whose(&Players::You),
                    ]))),
                    condition: None,
                    modifications: &[
                        Modification::AddKeywords(Keywords::TRAMPLE),
                        Modification::grant(0),
                    ],
                }),
            ])
            .grants(&[Ability::ward(Cost::mana(mana("{2}")))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PYRULEA: &str = Card::InvasionOfPyrulea;
    const OTHER: &str = Card::InvasionOfErgamon;
    const TRUGA: &str = "Truga Cliffcharger";

    const CAST: Scenario = Scenario::setup()
        .battlefield(P0, &[Card::Forest, Card::Island])
        .hand(P0, &[PYRULEA]);

    pub const SCENARIOS: &[Scenario] = &[
        // Sink into Stupor is the only card to scry, and it stays on top.
        CAST.titled("a modal double-faced card on top is drawn")
            .library(P0, &[Prop::Removal])
            .actions(&[
                ME.casts(PYRULEA),
                Resolve,
                Resolve,
                ME.done_picking(),
                ME.has(Zone::Hand, Prop::Removal, 1),
            ]),
        // Truga Cliffcharger is a transformed permanent, so its ward {2} counters the spell of a
        // player with no mana left.
        Scenario::new("Gargantuan Slabhorn gives ward to another transformed permanent")
            .interaction(&[OTHER])
            .permanents(
                P0,
                &[
                    Permanent::new(PYRULEA).transformed(),
                    Permanent::new(OTHER).transformed(),
                ],
            )
            .battlefield(P1, &[Card::Island; 3])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                THEM.casts(Prop::Removal),
                THEM.targets(TRUGA),
                ME.controls(TRUGA, 1),
                THEM.has(Zone::Graveyard, Prop::Removal, 1),
            ]),
    ];
}
