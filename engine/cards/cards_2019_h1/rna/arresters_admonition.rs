// Generated from the card store by `just card header`: notes go below the end marker.
//! Arrester's Admonition {2}{U}
//! Instant
//!
//! Return target creature to its owner's hand.
//! Addendum — If you cast this spell during your main phase, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ADDENDUM: Condition = Condition::AsCast(&Condition::During {
    turn: Some(Players::You),
    point: TurnPoint::Phase(TurnPhase::Main),
});

pub static CARD: CardDef = Printed::ArrestersAdmonition
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            return_to_hand(target()),
            if_then(ADDENDUM, &draw(you(), 1)),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .flavor_words(&[FlavorWord::last(0, "Addendum")])
    .card();
