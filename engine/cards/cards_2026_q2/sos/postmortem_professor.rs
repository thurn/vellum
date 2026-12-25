// Generated from the card store by `just card header`: notes go below the end marker.
//! Postmortem Professor {1}{B}
//! Creature — Zombie Warlock, 2/2
//!
//! This creature can't block.
//! Whenever this creature attacks, each opponent loses 1 life and you gain 1 life.
//! {1}{B}, Exile an instant or sorcery card from your graveyard: Return this card from your
//! graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread 591936903b70, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PostmortemProfessor
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        whenever_attacks(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ])),
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::exile(
                1,
                Zone::Graveyard,
                Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
            )],
        ))
        .in_graveyard()
        .effect(&return_to_battlefield(this())),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
