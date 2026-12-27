// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiery Impulse {R}
//! Instant
//!
//! Fiery Impulse deals 2 damage to target creature.
//! Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, Fiery
//! Impulse deals 3 damage instead.
// End of the generated card header.
// Provisional (unread 31529c1a1d97, proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FieryImpulse
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                )),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::instead_if(0, "Spell mastery")])
    .card();
