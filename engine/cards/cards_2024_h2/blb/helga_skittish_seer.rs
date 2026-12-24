// Generated from the card store by `just card header`: notes go below the end marker.
//! Helga, Skittish Seer {G}{W}{U}
//! Legendary Creature — Frog Druid, 1/3
//!
//! Whenever you cast a creature spell with mana value 4 or greater, you draw a card, gain 1 life,
//! and put a +1/+1 counter on Helga.
//! {T}: Add X mana of any one color, where X is Helga's power. Spend this mana only to cast
//! creature spells with mana value 4 or greater or creature spells with {X} in their mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BIG_OR_X: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[
        Filter::All(&[creature(), mana_value_at_least(4)]),
        Filter::All(&[creature(), Filter::ManaCostHasX]),
    ]),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::HelgaSkittishSeer
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::All(&[creature(), mana_value_at_least(4)]),
        ))
        .effect(&sequence(&[
            draw(you(), 1),
            gain_life(you(), 1),
            add_counters(this(), CounterKind::PlusOne, 1),
        ])),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted_of_one_color(Amount::Power(Objects::This))],
        )
        .spent_only(&BIG_OR_X),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
