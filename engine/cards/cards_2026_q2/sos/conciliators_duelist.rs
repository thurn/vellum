// Generated from the card store by `just card header`: notes go below the end marker.
//! Conciliator's Duelist {W}{W}{B}{B}
//! Creature — Kor Warlock, 4/3
//!
//! When this creature enters, draw a card. Each player loses 1 life.
//! Repartee — Whenever you cast an instant or sorcery spell that targets a creature, exile up to
//! one target creature. Return that card to the battlefield under its owner's control at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (unread e7c0a2fd95b8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::All(&[
            instant_or_sorcery(),
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::CREATURE),
                }),
                only: false,
            },
        ])
    },
);

pub static CARD: CardDef = Printed::ConciliatorsDuelist
    .abilities(&[
        when_enters(&sequence(&[draw(you(), 1), lose_life(each_player(), 1)])),
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[exile(target()), delay_with(2, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .flavor_words(&[FlavorWord::new(1, "Repartee")])
    .card();
