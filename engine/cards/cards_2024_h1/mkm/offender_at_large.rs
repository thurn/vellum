// Generated from the card store by `just card header`: notes go below the end marker.
//! Offender at Large {4}{R}
//! Creature — Giant Rogue, 5/4
//!
//! Disguise {4}{R} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn
//! it face up any time for its disguise cost.)
//! When this creature enters or is turned face up, up to one target creature gets +2/+0 until end
//! of turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static PUMP: Effect = modify(
    target(),
    &[Modification::ModifyPt(2, 0)],
    Duration::EndOfTurn,
);

pub static CARD: CardDef = Printed::OffenderAtLarge
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&PUMP),
        Ability::triggered(&Trigger::TURNED_FACE_UP)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&PUMP)
            .in_paragraph_before(),
    ])
    .casting(&[CastingOption::Disguise(Cost::mana(mana("{4}{R}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OFFENDER: &str = Card::OffenderAtLarge;
    const HIDDEN: &str = Card::BolracClanBasher;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Offender at Large pumps another face-down creature")
                .interaction(&[Card::BolracClanBasher])
                .hand(P0, &[HIDDEN, OFFENDER])
                .battlefield(P0, &[Card::Mountain; 8])
                .actions(&[
                    ME.casts_face(HIDDEN, FaceIx::DOWN_WARD),
                    Resolve,
                    ME.casts(OFFENDER),
                    Resolve,
                    ME.answers(DecisionKind::TargetCount, Pick::Number { n: 1 }),
                    ME.targets(HIDDEN),
                    Resolve,
                    ME.pt(HIDDEN, 4, 2),
                    ME.face_down(HIDDEN, 1),
                ]),
        ];
}
