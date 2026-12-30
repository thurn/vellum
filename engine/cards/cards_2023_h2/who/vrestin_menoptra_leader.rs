// Generated from the card store by `just card header`: notes go below the end marker.
//! Vrestin, Menoptra Leader {X}{G}{G}{W}
//! Legendary Creature — Alien Insect Scout, 0/0
//!
//! Flying
//! Vrestin enters with X +1/+1 counters on it.
//! When Vrestin enters, create X 1/1 green and white Alien Insect creature tokens with flying.
//! Whenever you attack with one or more Insects, put a +1/+1 counter on each of them.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Vrestin, Menoptra Leader
static ALIEN_INSECT: CardDef = Token::AlienInsectToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::VrestinMenoptraLeader
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        when_enters(&create_tokens_arriving(
            you(),
            &ALIEN_INSECT,
            Amount::X,
            Arrival::NONE,
        )),
        Ability::triggered(
            &const {
                Trigger::attack_with(
                    Players::You,
                    Filter::Subtype(Subtype::Insect),
                    Declared::at_least(1),
                )
            },
        )
        .effect(&add_counters(Objects::Carried, CounterKind::PlusOne, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&ALIEN_INSECT]);
