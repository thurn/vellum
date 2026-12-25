// Generated from the card store by `just card header`: notes go below the end marker.
//! Mila, Crafty Companion {1}{W}{W}
//! Legendary Creature — Fox, 2/3
//!
//! Whenever an opponent attacks one or more planeswalkers you control, put a loyalty counter on
//! each planeswalker you control.
//! Whenever a permanent you control becomes the target of a spell or ability an opponent controls,
//! you may draw a card.
//!
//! Lukka, Wayward Bonder {4}{R}{R}
//! Legendary Planeswalker — Lukka, loyalty 5
//!
//! +1: You may discard a card. If you do, draw a card. If a creature card was discarded this way,
//! draw two cards instead.
//! −2: Return target creature card from your graveyard to the battlefield. It gains haste. Exile it
//! at the beginning of your next upkeep.
//! −7: You get an emblem with "Whenever a creature you control enters, it deals damage equal to its
//! power to any target."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "A creature you control entered: it deals damage equal to its power to any target."
pub static EMBLEM: CardDef = card(
    "Lukka, Wayward Bonder Emblem",
    &[Face::EMPTY.abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        Subject::A(creature_you_control()),
    ))
    .target(&TargetSpec::any_target())
    .effect(&damage_from(
        Objects::TriggeredOn,
        &Recipients::target(vellum_card::SpecIx::new(0)),
        Amount::Power(Objects::TriggeredOn),
    ))])],
);

pub static CARD: CardDef = card_with_shape(
    Card::MilaCraftyCompanion,
    PrintedShape::MilaCraftyCompanion,
    &[
        Printed::MilaCraftyCompanion.abilities(&[
            Ability::triggered(&Trigger::attacks_your_planeswalkers(Players::EachOpponent)).effect(
                &add_counters(
                    permanents(Filter::All(&[Filter::Types(Types::PLANESWALKER), yours()])),
                    CounterKind::Loyalty,
                    1,
                ),
            ),
            Ability::triggered(
                &Trigger::of(
                    TriggerEvent::BecomesTargetOfSpellOrAbility,
                    Subject::A(yours()),
                )
                .whose(Players::EachOpponent),
            )
            .effect(&may(you(), &draw(you(), 1))),
        ]),
        Printed::LukkaWaywardBonder.abilities(&[
            Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
                may(you(), &discard(you(), 1)),
                if_then(
                    Condition::Did,
                    &if_else(
                        Condition::Is(those(), creature()),
                        &draw(you(), 2),
                        &draw(you(), 1),
                    ),
                ),
            ])),
            Ability::activated(Cost::loyalty(-2))
                .target(&TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::CREATURE), yours()]),
                ))
                .effect(&sequence(&[
                    return_to_battlefield(target()),
                    modify(
                        those(),
                        &[Modification::AddKeywords(Keywords::HASTE)],
                        Duration::Indefinite,
                    ),
                    delay_with(3, those()),
                ])),
            Ability::activated(Cost::loyalty(-7)).effect(&get_emblem(you(), &EMBLEM)),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next())
                .effect(&exile(carried_object())),
        ]),
    ],
)
.creating(&[&EMBLEM]);
