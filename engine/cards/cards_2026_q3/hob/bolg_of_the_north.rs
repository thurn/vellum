// Generated from the card store by `just card header`: notes go below the end marker.
//! Bolg of the North {3}{B}{R}
//! Legendary Creature — Goblin Soldier, 5/5
//!
//! When Bolg enters, you may sacrifice another creature. When you do, Bolg deals damage equal to
//! that creature's power to another target creature. If excess damage was dealt this way, amass
//! Goblins X, where X is that excess damage. (Put X +1/+1 counters on an Army you control. It's
//! also a Goblin. If you don't control an Army, create a 0/0 black Goblin Army creature token
//! first.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BolgOfTheNorth
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .effect(&sequence(&[
                may(
                    you(),
                    &sacrifice_another(you(), Filter::Types(Types::CREATURE)),
                ),
                reflexive_carrying(Condition::Did, 1, &Amount::Power(Objects::Sacrificed)),
            ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Carried,
                },
                if_then(
                    Condition::Compare(
                        Amount::ExcessDamage(target()),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                    &Effect::Amass {
                        player: you(),
                        army: crate::tokens::GOBLINS,
                        count: Amount::ExcessDamage(target()),
                    },
                ),
            ]))
            .where_x(),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::Name),
        (2, Reference::That(ReferenceNoun::Creature)),
    ])])
    .card()
    .creating(&[&crate::tokens::GOBLIN_ARMY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
