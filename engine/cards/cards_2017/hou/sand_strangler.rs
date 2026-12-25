// Generated from the card store by `just card header`: notes go below the end marker.
//! Sand Strangler {3}{R}
//! Creature — Beast, 3/3
//!
//! When this creature enters, if you control a Desert or there is a Desert card in your graveyard,
//! you may have this creature deal 3 damage to target creature.
// End of the generated card header.
// Provisional (unread 75163365abc8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SandStrangler
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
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
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
