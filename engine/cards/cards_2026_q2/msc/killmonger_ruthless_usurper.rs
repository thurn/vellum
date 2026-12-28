// Generated from the card store by `just card header`: notes go below the end marker.
//! Killmonger, Ruthless Usurper {2}{R}
//! Legendary Creature — Human Villain, 3/3
//!
//! Trample
//! Whenever Killmonger attacks, he gets +1/+0 until end of turn for each artifact defending player
//! controls.
//! Whenever Killmonger deals combat damage to a player, that player sacrifices an artifact of their
//! choice and you create a Treasure token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::KillmongerRuthlessUsurper
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        whenever_attacks(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::DefendingPlayer),
                ]))),
                &Amount::Fixed(0),
            )],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            sacrifice_chosen(that_player(), Filter::Types(Types::ARTIFACT), 1),
            create_tokens(you(), &TREASURE, 1),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&TREASURE]);
