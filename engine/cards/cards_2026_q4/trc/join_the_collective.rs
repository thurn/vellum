// Generated from the card store by `just card header`: notes go below the end marker.
//! Join the Collective {5}{W}{W}
//! Sorcery
//!
//! Destroy all creatures. Create X 1/1 colorless Borg artifact creature tokens, where X is the
//! number of nonartifact creatures destroyed this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Join the Collective
static BORG: CardDef = Token::BorgToken.card();

pub static CARD: CardDef = Printed::JoinTheCollective
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        destroy(permanents(Filter::Types(Types::CREATURE))),
        create_tokens_arriving(
            you(),
            &BORG,
            Amount::Count(&Objects::Matching(
                &Objects::Those,
                Filter::Not(&Filter::Types(Types::ARTIFACT)),
            )),
            Arrival::NONE,
        ),
    ]))])
    .card()
    .creating(&[&BORG]);
