// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Nation Cadets {R}
//! Creature — Human Soldier, 1/2
//!
//! This creature has firebending 2 as long as there's a Lesson card in your graveyard. (Whenever
//! this creature attacks, add {R}{R}. This mana lasts until end of combat.)
//! {2}: This creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireNationCadets
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Subtype(Subtype::Lesson),
                )),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::grant(0)],
        }),
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .grants(&[firebending(2)])
    .card();
