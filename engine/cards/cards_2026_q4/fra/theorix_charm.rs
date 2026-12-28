// Generated from the card store by `just card header`: notes go below the end marker.
//! Theorix Charm {U}{B}
//! Instant
//!
//! Choose one —
//! • Counter target noncreature spell unless its controller pays {2}.
//! • Target creature gets -2/-2 until end of turn.
//! • Mill three cards, then draw a card. (To mill three cards, put the top three cards of your
//! library into your graveyard.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONCREATURE_SPELL: TargetSpec = TargetSpec::one(
    TargetKind::Spell,
    Filter::Not(&Filter::Types(Types::CREATURE)),
);

pub static CARD: CardDef = Printed::TheorixCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &unless_its_controller_pays(&counter(target()), mana("{2}")),
            &[NONCREATURE_SPELL],
        ),
        Mode::new(
            &modify(
                target(),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(&sequence(&[mill(you(), 3), draw(you(), 1)]), &[]),
    ]))])
    .card();
