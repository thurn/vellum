// Generated from the card store by `just card header`: notes go below the end marker.
//! Paradox Zone {4}{G}
//! Enchantment
//!
//! This enchantment enters with a growth counter on it.
//! At the beginning of your end step, double the number of growth counters on this enchantment.
//! Then create a 0/0 green and blue Fractal creature token. Put X +1/+1 counters on it, where X is
//! the number of growth counters on this enchantment.
// End of the generated card header.
// Provisional (unread 81f04a9c36eb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Paradox Zone
static FRACTAL: CardDef = Token::FractalToken.card();

pub static CARD: CardDef = Printed::ParadoxZone
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Growth,
            &Amount::Fixed(1),
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .where_x()
            .joined(&[vellum_card::Join::StopThen, vellum_card::Join::Stop])
            .effect(&sequence(&[
                double_counters(this(), CounterKind::Growth),
                create_tokens(you(), &FRACTAL, 1),
                Effect::AddCounters {
                    objects: those(),
                    kind: CounterKind::PlusOne,
                    count: Amount::Counters(Objects::This, CounterKind::Growth),
                },
            ])),
    ])
    .card()
    .creating(&[&FRACTAL]);
