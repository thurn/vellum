// Generated from the card store by `just card header`: notes go below the end marker.
//! Code of Constraint {2}{U}
//! Instant
//!
//! Target creature gets -4/-0 until end of turn.
//! Draw a card.
//! Addendum — If you cast this spell during your main phase, tap that creature and it doesn't untap
//! during its controller's next untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ADDENDUM: Condition = Condition::AsCast(&Condition::During {
    turn: Some(Players::You),
    point: TurnPoint::Phase(TurnPhase::Main),
});

pub static CARD: CardDef = Printed::CodeOfConstraint
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(-4, 0)],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
            if_then(
                ADDENDUM,
                &sequence(&[Effect::Tap(target()), skip_next_untap(target())]),
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::Stop, Join::And])])
    .flavor_words(&[FlavorWord::last(0, "Addendum")])
    .card();
