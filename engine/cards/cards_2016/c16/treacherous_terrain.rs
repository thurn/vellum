// Generated from the card store by `just card header`: notes go below the end marker.
//! Treacherous Terrain {6}{R}{G}
//! Sorcery
//!
//! Treacherous Terrain deals damage to each opponent equal to the number of lands that player
//! controls.
//! Basic landcycling {2} ({2}, Discard this card: Search your library for a basic land card, reveal
//! it, put it into your hand, then shuffle.)
// End of the generated card header.
// Provisional (unread 6298e552cb19, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreacherousTerrain
    .abilities(&[
        Ability::spell().recipient_first().effect(&Effect::Damage(
            DamageInstruction::DealDamageSplit {
                from: this(),
                parts: &[(
                    Recipients::Players(each_opponent()),
                    Amount::Count(&permanents_controlled_by(
                        &Players::ThatPlayer,
                        Filter::Types(Types::LAND),
                    )),
                )],
            },
        )),
        Ability::typecycling(
            mana("{2}"),
            &typecycling_search(Filter::All(&[
                Filter::Supertypes(Supertypes::BASIC),
                Filter::Types(Types::LAND),
            ])),
        ),
    ])
    .card();
