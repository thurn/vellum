// Generated from the card store by `just card header`: notes go below the end marker.
//! Seeker of Insight {1}{U}
//! Creature — Human Wizard, 1/3
//!
//! {T}: Draw a card, then discard a card. Activate only if you've cast a noncreature spell this
//! turn.
// End of the generated card header.
// Provisional (unread e5da9e0e6cb1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeekerOfInsight
    .abilities(&[Ability::activated(Cost::TAP)
        .only_if(&Condition::CastSpellThisTurn(
            Players::You,
            &Filter::Not(&Filter::Types(Types::CREATURE)),
        ))
        .effect(&sequence(&[draw(you(), 1), discard(you(), 1)]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
