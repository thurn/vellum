// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanguine Praetor {6}{B}{B}
//! Creature — Avatar Praetor, 7/5
//!
//! {B}, Sacrifice a creature: Destroy each creature with the same mana value as the sacrificed
//! creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SanguinePraetor
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::sacrifice(creature())])).effect(
            &destroy(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::stat(
                    Stat::ManaValue,
                    Comparison::Equal,
                    StatValue::Amount(&Amount::ManaValue(Objects::Paid(CostAction::Sacrifice))),
                ),
            ]))),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PRAETOR: &str = Card::SanguinePraetor;
    const BEARS: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Sanguine Praetor destroys each creature with the sacrificed creature's mana value",
    )
    .battlefield(P0, &[PRAETOR, BEARS, Card::Swamp])
    .battlefield(P1, &[BEARS, Prop::Flier])
    .actions(&[
        ME.activates(PRAETOR, 0),
        ME.picks(BEARS),
        ME.has(Zone::Graveyard, BEARS, 1),
        THEM.has(Zone::Battlefield, BEARS, 1),
        Resolve,
        THEM.has(Zone::Graveyard, BEARS, 1),
        THEM.has(Zone::Battlefield, Prop::Flier, 1),
        ME.has(Zone::Battlefield, PRAETOR, 1),
    ])];
}
