// Generated from the card store by `just card header`: notes go below the end marker.
//! Summon: Fenrir {2}{G}
//! Enchantment Creature — Saga Wolf, 3/2
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Crescent Fang — Search your library for a basic land card, put it onto the battlefield
//! tapped, then shuffle.
//! II — Heavenward Howl — When you next cast a creature spell this turn, that creature enters with
//! an additional +1/+1 counter on it.
//! III — Ecliptic Growl — Draw a card if you control the creature with the greatest power or tied
//! for the greatest power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BASIC_LAND: Filter = Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]);
/// With no creature of yours there is nothing to compare, and 0 is not less than 0.
const A_CREATURE: Amount = Amount::Count(&permanents(creature_you_control()));
const YOURS: Amount = Amount::Greatest(Stat::Power, &permanents(creature_you_control()));
const ANYONES: Amount = Amount::Greatest(Stat::Power, &permanents(creature()));

pub static CARD: CardDef = Printed::SummonFenrir
    .abilities(&[
        Ability::chapter(1).effect(&search(you(), BASIC_LAND, Found::OntoBattlefieldTapped)),
        Ability::chapter(2).effect(&delay(3)),
        Ability::chapter(3).effect(&if_then(
            Condition::All(&[
                Condition::Compare(A_CREATURE, Comparison::AtLeast, Amount::Fixed(1)),
                Condition::Compare(YOURS, Comparison::AtLeast, ANYONES),
            ]),
            &draw(you(), 1),
        )),
        Ability::triggered(&Trigger::casts(Players::You, creature()).next_this_turn()).effect(
            &enters_with_additional(Objects::TriggeredOn, CounterKind::PlusOne, Amount::Fixed(1)),
        ),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Crescent Fang"),
        FlavorWord::new(1, "Heavenward Howl"),
        FlavorWord::new(2, "Ecliptic Growl"),
    ])
    .card();
