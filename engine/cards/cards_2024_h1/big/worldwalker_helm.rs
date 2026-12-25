// Generated from the card store by `just card header`: notes go below the end marker.
//! Worldwalker Helm {2}{U}
//! Artifact
//!
//! If you would create one or more artifact tokens, instead create those tokens plus an additional
//! Map token. (It's an artifact with "{1}, {T}, Sacrifice this token: Target creature you control
//! explores. Activate only as a sorcery.")
//! {1}{U}, {T}: Create a token that's a copy of target artifact token you control.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::MAP;

pub static CARD: CardDef = Printed::WorldwalkerHelm
    .abilities(&[
        Ability::replacing(&Replacement::plus_token_to(
            Players::You,
            Types::ARTIFACT,
            &MAP,
        )),
        Ability::activated(Cost::of(mana("{1}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Token,
                yours(),
            ])))
            .effect(&create_copy(you(), target())),
    ])
    .card()
    .creating(&[&MAP]);
