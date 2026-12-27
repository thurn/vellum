// Generated from the card store by `just card header`: notes go below the end marker.
//! Talus Paladin {3}{W}
//! Creature — Human Knight Ally, 2/3
//!
//! Whenever this creature or another Ally you control enters, you may have Allies you control gain
//! lifelink until end of turn, and you may put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ALLY_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        Filter::Whose(&Players::You),
    ])),
);
const YOUR_ALLIES: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Ally),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::TalusPaladin
    .abilities(&[Ability::triggered(&ALLY_ENTERS).effect(&sequence(&[
        may(
            you(),
            &modify(
                YOUR_ALLIES,
                &[Modification::AddKeywords(Keywords::LIFELINK)],
                Duration::EndOfTurn,
            ),
        ),
        may(you(), &add_counters(this(), CounterKind::PlusOne, 1)),
    ]))])
    .card();
