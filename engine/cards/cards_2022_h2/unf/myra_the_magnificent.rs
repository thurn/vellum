// Generated from the card store by `just card header`: notes go below the end marker.
//! Myra the Magnificent {2}{U}{R}
//! Legendary Creature — Human Performer, 2/4
//!
//! Whenever you cast an instant or sorcery spell from your hand, open an Attraction.
//! {X}, {T}: Exile target instant or sorcery card with mana value X from your graveyard and choose
//! an Attraction you control that doesn't have a midway counter on it. Put a midway counter on it.
//! For as long as that Attraction is on the battlefield, whenever you visit it, copy the exiled
//! card. You may cast the copy without paying its mana cost.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "An Attraction you control that doesn't have a midway counter on it."
const UNCOUNTED: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Attraction),
    Filter::Whose(&Players::You),
    Filter::Not(&Filter::WithCounter(Some(CounterKind::Midway))),
]);

pub static CARD: CardDef = Printed::MyraTheMagnificent
    .abilities(&[
        Ability::triggered(&Trigger::casts_from(
            Players::You,
            instant_or_sorcery(),
            Zone::Hand,
        ))
        .effect(&open_attractions(you(), 1)),
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    instant_or_sorcery(),
                    Filter::Whose(&Players::You),
                    mana_value_is_x(),
                ]),
            ))
            .effect(&sequence(&[
                exile(target()),
                choose(
                    you(),
                    permanents(UNCOUNTED),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                add_counters(those(), CounterKind::Midway, 1),
                delay_with(2, Objects::And(&Objects::Those, &Objects::ExiledThisWay)),
            ])),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Visited,
                Subject::Carried(Filter::Subtype(Subtype::Attraction)),
            )
            .whose(Players::You)
            .until(Duration::WhileFirstCarriedRemains),
        )
        .effect(&may_cast_copy_free(you(), other_carried())),
    ])
    .card();
