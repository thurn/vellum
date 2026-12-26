// Generated from the card store by `just card header`: notes go below the end marker.
//! Cherished Hatchling {1}{G}
//! Creature — Dinosaur, 2/1
//!
//! When this creature dies, you may cast Dinosaur spells this turn as though they had flash, and
//! whenever you cast a Dinosaur spell this turn, it gains "When this creature enters, you may have
//! it fight another target creature."
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CherishedHatchling
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::CastSpells(Filter::Subtype(Subtype::Dinosaur)),
                    when: When::AsInstant,
                },
                Duration::EndOfTurn,
            ),
            grant_trigger(1),
        ])),
        // The spell keeps the ability for as long as it exists, and so does the permanent it
        // becomes: no duration is stated.
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Subtype(Subtype::Dinosaur))
                .until(Duration::EndOfTurn),
        )
        .effect(&modify(
            Objects::TriggeredOn,
            &[Modification::Grant(GrantIx::new(0))],
            Duration::Indefinite,
        )),
    ])
    .grants(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
        .effect(&may(you(), &fight(this(), target())))])
    .card();
