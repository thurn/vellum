// Generated from the card store by `just card header`: notes go below the end marker.
//! Elrond, Moon-Reader {2}{U}
//! Legendary Creature — Elf Noble, 3/3
//!
//! Whenever you activate an ability of a creature, draw a card. This ability triggers only once
//! each turn.
//! {5}{U}{U}: Exile up to two other target nonland permanents you control. Return those cards to
//! the battlefield under their owner's control at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElrondMoonReader
    .abilities(&[
        Ability::triggered(&Trigger::activates_any_ability_of(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .triggers_once_each_turn()
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::mana(mana("{5}{U}{U}")))
            .target(
                &TargetSpec::up_to(
                    2,
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Not(&Filter::Types(Types::LAND)),
                        Filter::Whose(&Players::You),
                    ]),
                )
                .other(),
            )
            .effect(&sequence(&[exile(target()), delay_with(2, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
