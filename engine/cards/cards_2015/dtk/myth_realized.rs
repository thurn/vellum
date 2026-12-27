// Generated from the card store by `just card header`: notes go below the end marker.
//! Myth Realized {W}
//! Enchantment
//!
//! Whenever you cast a noncreature spell, put a lore counter on this enchantment.
//! {2}{W}: Put a lore counter on this enchantment.
//! {W}: Until end of turn, this enchantment becomes a Monk Avatar creature in addition to its other
//! types and gains "This creature's power and toughness are each equal to the number of lore
//! counters on it."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MythRealized
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&add_counters(
            this(),
            CounterKind::Lore,
            1,
        )),
        Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&add_counters(
            this(),
            CounterKind::Lore,
            1,
        )),
        Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Monk),
                Modification::AddSubtype(Subtype::Avatar),
                Modification::grant(0),
            ],
            Duration::EndOfTurn,
        )),
    ])
    // An ability that an effect gives is no characteristic-defining one (see CR 604.3a), so it
    // sets the base power and toughness as other effects do.
    .grants(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::SetBasePt(
            &Amount::Counters(Objects::This, CounterKind::Lore),
            &Amount::Counters(Objects::This, CounterKind::Lore),
        )],
    })])
    .card();
