// Generated from the card store by `just card header`: notes go below the end marker.
//! Vicious Offering {1}{B}
//! Instant
//!
//! Kicker—Sacrifice a creature. (You may sacrifice a creature in addition to any other costs as you
//! cast this spell.)
//! Target creature gets -2/-2 until end of turn. If this spell was kicked, that creature gets -5/-5
//! until end of turn instead.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViciousOffering
    .casting(&[CastingOption::Kicker {
        cost: ManaCost::NONE,
        min_x: 0,
        parts: &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    }])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &modify(
                target(),
                &[Modification::ModifyPt(-5, -5)],
                Duration::EndOfTurn,
            ),
            &modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OFFERING: &str = Card::ViciousOffering;

    /// A 5/6: -5/-5 leaves it a 0/1 and -2/-2 a 3/4, so both sizes are seen exactly.
    const DJINN: &str = Card::MahamotiDjinn;

    const KICKED: Action = Action::Cast {
        player: P0,
        card: OFFERING,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Vicious Offering unkicked gives -2/-2 until end of turn")
            .hand(P0, &[OFFERING])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Prop::Vanilla])
            .battlefield(P1, &[DJINN])
            .actions(&[
                ME.casts(OFFERING),
                ME.targets(DJINN),
                Resolve,
                THEM.pt(DJINN, 3, 4),
                ME.controls(Prop::Vanilla, 1),
                advance_to(2, TurnStep::Upkeep),
                THEM.pt(DJINN, 5, 6),
            ]),
        Scenario::new("Vicious Offering kicked by sacrificing a creature gives -5/-5 instead")
            .hand(P0, &[OFFERING])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Prop::Vanilla])
            .battlefield(P1, &[DJINN])
            .actions(&[
                KICKED,
                ME.targets(DJINN),
                ME.picks(Prop::Vanilla),
                ME.controls(Prop::Vanilla, 0),
                Resolve,
                THEM.pt(DJINN, 0, 1),
                advance_to(2, TurnStep::Upkeep),
                THEM.pt(DJINN, 5, 6),
            ]),
    ];
}
