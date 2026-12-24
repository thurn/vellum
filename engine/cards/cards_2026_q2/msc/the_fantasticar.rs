// Generated from the card store by `just card header`: notes go below the end marker.
//! The Fantasticar {3}
//! Legendary Artifact — Vehicle, 4/4
//!
//! Flying
//! Whenever you cast a noncreature spell, you may have The Fantasticar become an artifact creature
//! until end of turn.
//! Whenever you cast your fourth noncreature spell each turn, you may sacrifice The Fantasticar. If
//! you do, create four 4/4 colorless Construct artifact creature tokens with flying and haste.
// End of the generated card header.
// Provisional (unread 26bb4bea1932, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Fantasticar
static CONSTRUCT: CardDef = Token::ConstructToken
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .card();

pub static CARD: CardDef = Printed::TheFantasticar
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&may(
            you(),
            &modify(
                this(),
                &[Modification::AddTypes(
                    Types::ARTIFACT.union(Types::CREATURE),
                )],
                Duration::EndOfTurn,
            ),
        )),
        Ability::triggered(
            &Trigger::casts(Players::You, noncreature()).numbered(CastNumber::ByCasterMatching(4)),
        )
        .effect(&sequence(&[
            may(you(), &sacrifice(this())),
            if_then(Condition::Did, &create_tokens(you(), &CONSTRUCT, 4)),
        ])),
    ])
    .card()
    .creating(&[&CONSTRUCT]);
