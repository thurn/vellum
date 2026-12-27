// Generated from the card store by `just card header`: notes go below the end marker.
//! Qasali Ambusher {1}{G}{W}
//! Creature — Cat Warrior, 2/3
//!
//! Reach
//! If a creature is attacking you and you control a Forest and a Plains, you may cast this creature
//! without paying its mana cost and as though it had flash.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CONDITION: Condition = Condition::All(&[
    Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::AttackingPlayer(&Players::You),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ),
    Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Forest),
            Filter::Whose(&Players::You),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ),
    Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Plains),
            Filter::Whose(&Players::You),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ),
]);

pub static CARD: CardDef = Printed::QasaliAmbusher
    .keywords(Keywords::REACH)
    .casting(&[CastingOption::alternative_if_as_instant(
        &CONDITION,
        ManaCost::NONE,
        &[],
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AMBUSHER: &str = Card::QasaliAmbusher;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("cast free as though it had flash while attacked with Forest and Plains")
                .hand(P0, &[AMBUSHER])
                .battlefield(P0, &[Card::Forest, Card::Plains])
                .battlefield(P1, &[Prop::Vanilla])
                .actions(&[
                    advance_to(2, TurnStep::BeginningOfCombat),
                    THEM.passes(),
                    THEM.attacks_with(Prop::Vanilla),
                    Action::Cast {
                        player: P0,
                        card: AMBUSHER,
                        face: FaceIx::FRONT,
                        costs: Castings::only(0),
                    },
                    ME.controls(AMBUSHER, 1),
                ]),
        ];
}
