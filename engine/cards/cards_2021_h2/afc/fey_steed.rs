// Generated from the card store by `just card header`: notes go below the end marker.
//! Fey Steed {2}{W}{W}
//! Creature — Elk, 4/4
//!
//! Whenever this creature attacks, another target attacking creature you control gains
//! indestructible until end of turn.
//! Whenever a creature or planeswalker you control becomes the target of a spell or ability an
//! opponent controls, you may draw a card.
// End of the generated card header.
// Provisional (unread 2e8168557dc0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::BecomesTargetOfSpellOrAbility,
    vellum_card::Subject::A(Filter::AnyOf(&[
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        Filter::All(&[
            Filter::Types(Types::PLANESWALKER),
            Filter::Whose(&Players::You),
        ]),
    ])),
)
.whose(Players::EachOpponent);

pub static CARD: CardDef = Printed::FeySteed
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Attacking,
                    ]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&TRIGGER_0).effect(&may(you(), &draw(you(), 1))),
    ])
    .card();
