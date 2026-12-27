// Generated from the card store by `just card header`: notes go below the end marker.
//! Gruul Charm {R}{G}
//! Instant
//!
//! Choose one —
//! • Creatures without flying can't block this turn.
//! • Gain control of all permanents you own.
//! • Gruul Charm deals 3 damage to each creature with flying.
// End of the generated card header.
// Provisional (unread 98842198f2f2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GruulCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                    ]))),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            &[],
        ),
        Mode::new(
            &modify(
                permanents(Filter::Owned(&Players::You)),
                &[Modification::Control],
                Duration::Indefinite,
            ),
            &[],
        ),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                ]))),
                amount: Amount::Fixed(3),
            },
            &[],
        ),
    ]))])
    .card();
