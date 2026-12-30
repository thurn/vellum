// Generated from the card store by `just card header`: notes go below the end marker.
//! Celestine, the Living Saint {4}{W}
//! Legendary Creature — Human Warrior, 3/4
//!
//! Flying, lifelink
//! Healing Tears — At the beginning of your end step, return target creature card with mana value X
//! or less from your graveyard to the battlefield, where X is the amount of life you gained this
//! turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GAINED: Amount = Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn);

pub static CARD: CardDef = Printed::CelestineTheLivingSaint
    .keywords(Keywords::FLYING.union(Keywords::LIFELINK))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                creature(),
                yours(),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::AtMost,
                    StatValue::Amount(&GAINED),
                ),
            ])))
            .effect(&return_to_battlefield(target()))
            .where_x(),
    ])
    .flavor_words(&[FlavorWord::new(0, "Healing Tears")])
    .card();
