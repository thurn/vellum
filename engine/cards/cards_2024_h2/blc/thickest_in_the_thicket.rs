// Generated from the card store by `just card header`: notes go below the end marker.
//! Thickest in the Thicket {3}{G}{G}
//! Enchantment
//!
//! When this enchantment enters, put X +1/+1 counters on target creature, where X is that
//! creature's power.
//! At the beginning of your end step, draw two cards if you control the creature with the greatest
//! power or tied for the greatest power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const YOUR_CREATURES: Objects = permanents(Filter::All(&[creature(), yours()]));
const HAS_THE_GREATEST: Condition = Condition::All(&[
    exists(&YOUR_CREATURES),
    Condition::Compare(
        Amount::Greatest(Stat::Power, &YOUR_CREATURES),
        Comparison::AtLeast,
        Amount::Greatest(Stat::Power, &permanents(creature())),
    ),
]);

pub static CARD: CardDef = Printed::ThickestInTheThicket
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Power(Objects::Target(SpecIx::new(0))),
            }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .effect(&if_then(HAS_THE_GREATEST, &draw(you(), 2))),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
