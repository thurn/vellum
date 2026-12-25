// Generated from the card store by `just card header`: notes go below the end marker.
//! Divergent Equation {X}{X}{U}
//! Instant
//!
//! Return up to X target instant and/or sorcery cards from your graveyard to your hand.
//! Exile Divergent Equation.
// End of the generated card header.
// Provisional (unread be0faff94419, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DivergentEquation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_x(
            TargetKind::GraveyardCard,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&sequence(&[return_to_hand(target()), exile(this())]))])
    .card();
