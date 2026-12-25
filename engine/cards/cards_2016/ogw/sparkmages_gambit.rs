// Generated from the card store by `just card header`: notes go below the end marker.
//! Sparkmage's Gambit {1}{R}
//! Sorcery
//!
//! Sparkmage's Gambit deals 1 damage to each of up to two target creatures. Those creatures can't
//! block this turn.
// End of the generated card header.
// Provisional (unread 3ad6d4d853fa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SparkmagesGambit
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            },
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
