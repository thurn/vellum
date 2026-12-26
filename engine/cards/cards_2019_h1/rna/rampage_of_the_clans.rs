// Generated from the card store by `just card header`: notes go below the end marker.
//! Rampage of the Clans {3}{G}
//! Instant
//!
//! Destroy all artifacts and enchantments. For each permanent destroyed this way, its controller
//! creates a 3/3 green Centaur creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CENTAUR: CardDef = Token::CentaurToken.card();

pub static CARD: CardDef = Printed::RampageOfTheClans
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::ENCHANTMENT),
        ]))),
        for_each_player(
            each_player(),
            &create_tokens_arriving(
                that_player(),
                &CENTAUR,
                Amount::ThoseOf(that_player()),
                Arrival::NONE,
            ),
        ),
    ]))])
    .card()
    .creating(&[&CENTAUR]);
