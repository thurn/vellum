// Generated from the card store by `just card header`: notes go below the end marker.
//! Renegade's Getaway {2}{B}
//! Instant
//!
//! Target permanent gains indestructible until end of turn. Create a 1/1 colorless Servo artifact
//! creature token. (Effects that say "destroy" don't destroy a permanent with indestructible, and
//! if it's a creature, it can't be destroyed by damage.)
// End of the generated card header.
// Phase draft 286bbbe897a4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Renegade's Getaway
static SERVO: CardDef = Token::ServoToken.card();

pub static CARD: CardDef = Printed::RenegadesGetaway
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            create_tokens(you(), &SERVO, 1),
        ]))])
    .card()
    .creating(&[&SERVO]);
