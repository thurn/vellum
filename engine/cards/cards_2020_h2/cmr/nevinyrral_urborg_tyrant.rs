// Generated from the card store by `just card header`: notes go below the end marker.
//! Nevinyrral, Urborg Tyrant {3}{W}{U}{B}
//! Legendary Creature — Zombie Wizard, 3/6
//!
//! Hexproof from artifacts, creatures, and enchantments
//! When Nevinyrral enters, create a tapped 2/2 black Zombie creature token for each creature that
//! died this turn.
//! When Nevinyrral dies, you may pay {1}. When you do, destroy all artifacts, creatures, and
//! enchantments.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Nevinyrral, Urborg Tyrant
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::NevinyrralUrborgTyrant
    .keywords(
        Keywords::HEXPROOF_FROM_ARTIFACTS
            .union(Keywords::HEXPROOF_FROM_CREATURES)
            .union(Keywords::HEXPROOF_FROM_ENCHANTMENTS),
    )
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &ZOMBIE,
            Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
            Arrival::TAPPED,
        )),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&destroy(permanents(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ENCHANTMENT),
        ])))),
    ])
    .card()
    .creating(&[&ZOMBIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
