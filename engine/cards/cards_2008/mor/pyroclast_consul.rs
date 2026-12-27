// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyroclast Consul {3}{R}{R}
//! Creature — Elemental Shaman, 3/3
//!
//! Kinship — At the beginning of your upkeep, you may look at the top card of your library. If it
//! shares a creature type with this creature, you may reveal it. If you do, this creature deals 2
//! damage to each creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KINSHIP: Effect = sequence(&[
    may(you(), &look_at(you(), top_of_library(&Players::You, 1))),
    if_then(
        Condition::Is(
            those(),
            Filter::SharesCreatureTypeWithObjects(&Objects::This),
        ),
        &sequence(&[
            may(you(), &reveal(those())),
            if_then(
                if_you_do(),
                &Effect::DealDamage {
                    to: Recipients::Permanents(permanents(creature())),
                    amount: Amount::Fixed(2),
                },
            ),
        ]),
    ),
]);
pub static CARD: CardDef = Printed::PyroclastConsul
    .abilities(&[Ability::triggered(&Trigger::step(TurnStep::Upkeep, you())).effect(&KINSHIP)])
    .flavor_words(&[FlavorWord::new(0, "Kinship")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
