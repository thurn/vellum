// Generated from the card store by `just card header`: notes go below the end marker.
//! Norin the Wary {R}
//! Legendary Creature — Human Warrior, 2/1
//!
//! When a player casts a spell or a creature attacks, exile Norin. Return it to the battlefield
//! under its owner's control at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread 942252bd0a97, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = sequence(&[exile(this()), delay_with(2, those())]);

pub static CARD: CardDef = Printed::NorinTheWary
    .abilities(&[
        Ability::triggered(&Trigger::casts(each_player(), Filter::Any)).effect(&JOINED_EFFECT_0),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&JOINED_EFFECT_0)
        .in_paragraph_before(),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
