// Generated from the card store by `just card header`: notes go below the end marker.
//! Meren of Clan Nel Toth {2}{B}{G}
//! Legendary Creature — Human Shaman, 3/4
//!
//! Whenever another creature you control dies, you get an experience counter.
//! At the beginning of your end step, choose target creature card in your graveyard. If that card's
//! mana value is less than or equal to the number of experience counters you have, return it to the
//! battlefield. Otherwise, put it into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MerenOfClanNelToth
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_player_counters(
            you(),
            CounterKind::Experience,
            1,
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[creature(), Filter::Owned(&Players::You)]),
            ))
            .effect(&if_else(
                Condition::Compare(
                    Amount::ManaValue(target()),
                    Comparison::AtMost,
                    Amount::PlayerCounters(Players::You, CounterKind::Experience),
                ),
                &put_onto_battlefield(&onto_battlefield(target())),
                &return_to_hand(target()),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
