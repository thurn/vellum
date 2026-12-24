// Generated from the card store by `just card header`: notes go below the end marker.
//! Scout the Wilderness {2}{G}
//! Sorcery
//!
//! Kicker {1}{W} (You may pay an additional {1}{W} as you cast this spell.)
//! Search your library for a basic land card, put it onto the battlefield tapped, then shuffle. If
//! this spell was kicked, create two 1/1 white Soldier creature tokens.
// End of the generated card header.
// Provisional (unread 238bc9c921ca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Scout the Wilderness
static SOLDIER: CardDef = Token::SoldierTokenW.card();

pub static CARD: CardDef = Printed::ScoutTheWilderness
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        ),
        if_then(
            Condition::Paid(CastingKind::Kicker),
            &create_tokens(you(), &SOLDIER, 2),
        ),
    ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card()
    .creating(&[&SOLDIER]);
