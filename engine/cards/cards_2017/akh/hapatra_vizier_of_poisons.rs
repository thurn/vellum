// Generated from the card store by `just card header`: notes go below the end marker.
//! Hapatra, Vizier of Poisons {B}{G}
//! Legendary Creature — Human Cleric, 2/2
//!
//! Whenever Hapatra deals combat damage to a player, you may put a -1/-1 counter on target
//! creature.
//! Whenever you put one or more -1/-1 counters on a creature, create a 1/1 green Snake creature
//! token with deathtouch.
// End of the generated card header.
// Provisional (unread 5c9d8e8db9ae, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hapatra, Vizier of Poisons
static SNAKE: CardDef = Token::SnakeTokenG11.keywords(Keywords::DEATHTOUCH).card();

pub static CARD: CardDef = Printed::HapatraVizierOfPoisons
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &add_counters(target(), CounterKind::MinusOne, 1),
            )),
        Ability::triggered(
            &const {
                Trigger::counters_put(
                    Some(CounterKind::MinusOne),
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
                .batched()
                .whose(Players::You)
            },
        )
        .effect(&create_tokens(you(), &SNAKE, 1)),
    ])
    .card()
    .creating(&[&SNAKE]);
