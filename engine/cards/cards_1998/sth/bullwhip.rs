// Generated from the card store by `just card header`: notes go below the end marker.
//! Bullwhip {4}
//! Artifact
//!
//! {2}, {T}: This artifact deals 1 damage to target creature. That creature attacks this turn if
//! able.
// End of the generated card header.
// Provisional (unread d6bd2e78accd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Bullwhip
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(1),
                },
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::MustAttack(target()),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ]))],
    )
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
