// Generated from the card store by `just card header`: notes go below the end marker.
//! Lord of Shatterskull Pass {3}{R}
//! Creature — Minotaur Shaman, 3/3
//!
//! Level up {1}{R} ({1}{R}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 1-5
//! 6/6
//! LEVEL 6+
//! 6/6
//! Whenever this creature attacks, it deals 6 damage to each creature defending player controls.
// End of the generated card header.
// Provisional (unread 93eb215d1749, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LordOfShatterskullPass
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{1}{R}"))),
        Ability::static_ability(&LayerSpec::leveled::<1, 5>(&[Modification::SetBasePt(
            &Amount::Fixed(6),
            &Amount::Fixed(6),
        )])),
        Ability::static_ability(&LayerSpec::leveled_from::<6>(&[
            Modification::SetBasePt(&Amount::Fixed(6), &Amount::Fixed(6)),
            Modification::grant(0),
        ])),
    ])
    .grants(&[whenever_attacks(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::DefendingPlayer),
        ]))),
        amount: Amount::Fixed(6),
    })])
    .card();
