// Generated from the card store by `just card header`: notes go below the end marker.
//! Matsu-Tribe Decoy {2}{G}
//! Creature — Snake Warrior, 1/3
//!
//! {2}{G}: Target creature blocks this creature this turn if able.
//! Whenever this creature deals combat damage to a creature, tap that creature and it doesn't untap
//! during its controller's next untap step.
// End of the generated card header.
// Provisional (unread 76aa0c41fa5b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MatsuTribeDecoy
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{G}")))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BlocksIfAble {
                        blockers: target(),
                        attackers: this(),
                    },
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&sequence(&[
            Effect::Tap(that_card()),
            skip_next_untap(that_card()),
        ])),
    ])
    .card();
