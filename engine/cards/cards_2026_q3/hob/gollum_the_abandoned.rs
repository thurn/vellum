// Generated from the card store by `just card header`: notes go below the end marker.
//! Gollum the Abandoned {1}{B}
//! Legendary Creature — Halfling Horror, 2/2
//!
//! Gollum can't block.
//! When Gollum enters, exile up to one target card from an opponent's graveyard. Each opponent
//! loses 2 life.
//! {2}, Sacrifice an artifact or creature: Return this card from your graveyard to your hand.
//! Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GollumTheAbandoned
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::Owned(&Players::EachOpponent),
            ))
            .effect(&sequence(&[exile(target()), lose_life(each_opponent(), 2)])),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::sacrifice(Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]))],
        ))
        .as_a_sorcery()
        .in_graveyard()
        .effect(&return_to_hand(this())),
    ])
    .card();
