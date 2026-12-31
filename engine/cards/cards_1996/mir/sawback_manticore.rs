// Generated from the card store by `just card header`: notes go below the end marker.
//! Sawback Manticore {3}{R}{G}
//! Creature — Manticore, 2/4
//!
//! {4}: This creature gains flying until end of turn.
//! {1}: This creature deals 2 damage to target attacking or blocking creature. Activate only if
//! this creature is attacking or blocking and only once each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FIGHTING: Filter = Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]);

pub static CARD: CardDef = Printed::SawbackManticore
    .abilities(&[
        Ability::activated(Cost::mana(mana("{4}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{1}")))
            .only_if(&Condition::Is(this(), FIGHTING))
            .once_each_turn()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), FIGHTING]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            }),
    ])
    .card();
