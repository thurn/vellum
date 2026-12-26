// Generated from the card store by `just card header`: notes go below the end marker.
//! Arrester's Zeal {W}
//! Instant
//!
//! Target creature gets +2/+2 until end of turn.
//! Addendum — If you cast this spell during your main phase, that creature gains flying until end
//! of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ADDENDUM: Condition = Condition::AsCast(&Condition::During {
    turn: Some(Players::You),
    point: TurnPoint::Phase(TurnPhase::Main),
});

pub static CARD: CardDef = Printed::ArrestersZeal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            if_then(
                ADDENDUM,
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::FLYING)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .flavor_words(&[FlavorWord::last(0, "Addendum")])
    .card();
