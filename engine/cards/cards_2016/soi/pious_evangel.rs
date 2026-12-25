// Generated from the card store by `just card header`: notes go below the end marker.
//! Pious Evangel {2}{W}
//! Creature — Human Cleric, 2/2
//!
//! Whenever this creature or another creature you control enters, you gain 1 life.
//! {2}, {T}, Sacrifice another permanent: Transform this creature.
//!
//! Wayward Disciple
//! Creature — Human Cleric, 2/4
//!
//! Whenever this creature or another creature you control dies, target opponent loses 1 life and
//! you gain 1 life.
// End of the generated card header.
// Provisional (unread b68c68710455, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);
const TRIGGER_100: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = card_with_shape(
    Card::PiousEvangel,
    PrintedShape::PiousEvangel,
    &[
        Printed::PiousEvangel.abilities(&[
            Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1)),
            Ability::activated(Cost::of(
                mana("{2}"),
                &[CostPart::TAP, CostPart::sacrifice_another(Filter::Any)],
            ))
            .effect(&transform(this())),
        ]),
        Printed::WaywardDisciple
            .abilities(&[Ability::triggered(&TRIGGER_100)
                .target(&TargetSpec::opponent())
                .effect(&sequence(&[
                    lose_life(target_player(), 1),
                    gain_life(you(), 1),
                ]))])
            .wordings(&[Wording::of(0).joined(&[Join::And])]),
    ],
);
