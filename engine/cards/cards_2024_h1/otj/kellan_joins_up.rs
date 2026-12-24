// Generated from the card store by `just card header`: notes go below the end marker.
//! Kellan Joins Up {G}{W}{U}
//! Legendary Enchantment
//!
//! When Kellan Joins Up enters, you may exile a nonland card with mana value 3 or less from your
//! hand. If you do, it becomes plotted. (You may cast it as a sorcery on a later turn without
//! paying its mana cost.)
//! Whenever a legendary creature you control enters, put a +1/+1 counter on each creature you
//! control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LEGENDARY_CREATURE_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Supertypes(Supertypes::LEGENDARY),
    ])),
);

static EXILE_AND_PLOT: Effect = sequence(&[
    may_choose(
        you(),
        cards_in(
            Zone::Hand,
            &you(),
            Filter::All(&[nonland(), mana_value_at_most(3)]),
        ),
        Prompt::new(Purpose::Choose)
            .most(1)
            .places(Place::Exile, Place::None),
    ),
    exile(those()),
    if_then(
        Condition::Did,
        &permit_cast(you(), those(), Duration::Indefinite, CastTerms::PLOTTED),
    ),
]);

pub static CARD: CardDef = Printed::KellanJoinsUp
    .abilities(&[
        when_enters(&EXILE_AND_PLOT),
        Ability::triggered(&LEGENDARY_CREATURE_ENTERS).effect(&add_counters(
            permanents(Filter::All(&[creature(), yours()])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
