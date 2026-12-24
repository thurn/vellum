// Generated from the card store by `just card header`: notes go below the end marker.
//! Secure the Scene {4}{W}
//! Sorcery
//!
//! Exile target nonland permanent. Its controller creates a 1/1 white Soldier creature token.
// End of the generated card header.
// Provisional (unread c9b4243f516a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Secure the Scene
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::SecureTheScene
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[
            exile(target()),
            create_tokens(controller_of(nth_target(0)), &SOLDIER, 1),
        ]))])
    .card()
    .creating(&[&SOLDIER]);
