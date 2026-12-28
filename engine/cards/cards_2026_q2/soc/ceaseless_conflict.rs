// Generated from the card store by `just card header`: notes go below the end marker.
//! Ceaseless Conflict {3}{W}{W}
//! Sorcery
//!
//! Destroy all creatures. Then create a 3/2 red and white Spirit creature token for each nontoken
//! creature you controlled that was destroyed this way.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ceaseless Conflict
static SPIRIT: CardDef = Token::SpiritTokenWr32.card();

/// "Nontoken creature you controlled".
const YOUR_NONTOKENS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Token),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::CeaselessConflict
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::Types(Types::CREATURE))),
        create_tokens_arriving(
            you(),
            &SPIRIT,
            Amount::DestroyedMatching(&YOUR_NONTOKENS),
            Arrival::NONE,
        ),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card()
    .creating(&[&SPIRIT]);
