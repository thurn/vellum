// Generated from the card store by `just card header`: notes go below the end marker.
//! Glacial Grasp {2}{U}
//! Instant
//!
//! Tap target creature. Its controller mills two cards. That creature doesn't untap during its
//! controller's next untap step. (They put the top two cards of their library into their
//! graveyard.)
//! Draw a card.
// End of the generated card header.
// Provisional (unread ef6e4783cc3c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlacialGrasp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::Tap(target()),
            mill(controller_of(target()), 2),
            skip_next_untap(target()),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::Stop]).refers(&[
        (0, Reference::It),
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();
