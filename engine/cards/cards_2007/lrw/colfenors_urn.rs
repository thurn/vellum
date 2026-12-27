// Generated from the card store by `just card header`: notes go below the end marker.
//! Colfenor's Urn {3}
//! Artifact
//!
//! Whenever a creature with toughness 4 or greater is put into your graveyard from the battlefield,
//! you may exile it.
//! At the beginning of the end step, if three or more cards have been exiled with this artifact,
//! sacrifice it. If you do, return those cards to the battlefield under their owner's control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::{Subject, TriggerEvent};

const TOUGH_CREATURE_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[
        creature(),
        toughness_at_least(4),
        Filter::Owned(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ColfenorsUrn
    .abilities(&[
        Ability::triggered(&TOUGH_CREATURE_DIES)
            .effect(&may(you(), &exile_linked(that_card_where_it_went()))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::ExiledWithThis),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&sequence(&[
                sacrifice(this()),
                if_then(if_you_do(), &return_to_battlefield(exiled_with_this())),
            ])),
    ])
    .card();
