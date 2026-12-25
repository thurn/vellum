// Generated from the card store by `just card header`: notes go below the end marker.
//! Gangrenous Zombies {1}{B}{B}
//! Creature — Zombie, 2/2
//!
//! {T}, Sacrifice this creature: This creature deals 1 damage to each creature and each player. If
//! you control a snow Swamp, this creature deals 2 damage to each creature and each player instead.
// End of the generated card header.
// Provisional (unread 7866414850e2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GangrenousZombies
    .abilities(&[Ability::activated(tap_and_sacrifice()).effect(&if_else(
        Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Swamp),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
                Filter::Supertypes(Supertypes::SNOW),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        &Effect::DealDamage {
            to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(2),
        },
        &Effect::DealDamage {
            to: Recipients::Both(each_player(), permanents(Filter::Types(Types::CREATURE))),
            amount: Amount::Fixed(1),
        },
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::Name)])])
    .flavor_words(&[FlavorWord::instead_if(0, "")])
    .card();
