// Generated from the card store by `just card header`: notes go below the end marker.
//! Release the Gremlins {X}{X}{R}
//! Sorcery
//!
//! Destroy X target artifacts. Create X 2/2 red Gremlin creature tokens.
// End of the generated card header.
// Provisional (unread 79c51b7b578a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Release the Gremlins
static GREMLIN: CardDef = Token::GremlinToken.card();

pub static CARD: CardDef = Printed::ReleaseTheGremlins
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&sequence(&[
            destroy(target()),
            create_tokens_arriving(you(), &GREMLIN, Amount::X, Arrival::NONE),
        ]))])
    .card()
    .creating(&[&GREMLIN]);
