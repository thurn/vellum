// Generated from the card store by `just card header`: notes go below the end marker.
//! Infesting Radroach {2}{B}
//! Creature — Insect Mutant, 2/2
//!
//! Flying
//! This creature can't block.
//! Whenever this creature deals combat damage to a player, they get that many rad counters.
//! Whenever an opponent mills a nonland card, if this creature is in your graveyard, you may return
//! it to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfestingRadroach
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &Effect::AddPlayerCounters {
                player: that_player(),
                kind: CounterKind::Rad,
                count: Amount::Carried,
            },
        ),
        Ability::triggered(&const { Trigger::mills(Players::EachOpponent, nonland(), false) })
            .in_graveyard()
            .only_if(&exists(&this_card_in_graveyard()))
            .effect(&may(you(), &return_to_hand(this()))),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
