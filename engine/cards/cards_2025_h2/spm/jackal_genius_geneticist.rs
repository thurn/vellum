// Generated from the card store by `just card header`: notes go below the end marker.
//! Jackal, Genius Geneticist {G}{U}
//! Legendary Creature — Human Scientist Villain, 1/1
//!
//! Trample
//! Whenever you cast a creature spell with mana value equal to Jackal's power, copy that spell,
//! except the copy isn't legendary. Then put a +1/+1 counter on Jackal. (The copy becomes a token.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static JACKAL_POWER: Amount = Amount::Power(Objects::This);

pub static CARD: CardDef = Printed::JackalGeniusGeneticist
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::All(&[
            creature(),
            Filter::stat(
                Stat::ManaValue,
                Comparison::Equal,
                StatValue::Amount(&JACKAL_POWER),
            ),
        ]),
    ))
    .effect(&sequence(&[
        // The copy keeps the spell's targets: the card offers no new ones.
        Effect::CopySpell {
            spells: Objects::TriggeredOn,
            count: Amount::Fixed(1),
            except: Some(ExceptIx::new(0)),
            new_targets: false,
            controller: Players::You,
        },
        add_counters(this(), CounterKind::PlusOne, 1),
    ]))])
    .excepts(&[CopyException::NOT_LEGENDARY])
    .card();
