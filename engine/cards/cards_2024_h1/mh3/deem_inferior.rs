// Generated from the card store by `just card header`: notes go below the end marker.
//! Deem Inferior {3}{U}
//! Sorcery
//!
//! This spell costs {1} less to cast for each card you've drawn this turn.
//! The owner of target nonland permanent puts it into their library second from the top or on the
//! bottom.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CARDS_DRAWN: Amount = Amount::CardsDrawn(Players::You);

pub static CARD: CardDef = Printed::DeemInferior
    .abilities(&[
        Ability::rule_change(&RuleChange::costs_less_for_each(&CARDS_DRAWN)).on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::permanent(nonland()))
            .effect(&put_into_library(
                target(),
                LibraryPosition::FromTopOrBottom(2),
            )),
    ])
    .card();
