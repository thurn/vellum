// Generated from the card store by `just card header`: notes go below the end marker.
//! Glory to the Empire! {5}{R}
//! Enchantment
//!
//! When this enchantment enters, create a number of 2/1 red Klingon Warrior creature tokens with
//! haste equal to the number of opponents you have.
//! Creatures you control have melee. (Whenever a creature with melee attacks, it gets +1/+1 until
//! end of turn for each opponent you attacked this combat.)
// End of the generated card header.
// Provisional (unread 501ebccb1db2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Glory to the Empire!
static KLINGON_WARRIOR: CardDef = Token::KlingonWarriorToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::GloryToTheEmpire
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &KLINGON_WARRIOR,
            Amount::PlayersWho(Players::EachOpponent, &Condition::All(&[])),
            Arrival::NONE,
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::MELEE])
    .card()
    .creating(&[&KLINGON_WARRIOR]);
