// Generated from the card store by `just card header`: notes go below the end marker.
//! Wretched Camel {1}{B}
//! Creature — Zombie Camel, 2/1
//!
//! When this creature dies, if you control a Desert or there is a Desert card in your graveyard,
//! target player discards a card.
// End of the generated card header.
// Provisional (unread ef7eb9a02e94, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WretchedCamel
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .only_if(&Condition::Any(&[
            Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Desert),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Subtype(Subtype::Desert),
                )),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
        ]))
        .target(&TargetSpec::player())
        .effect(&discard(target_player(), 1))])
    .card();
