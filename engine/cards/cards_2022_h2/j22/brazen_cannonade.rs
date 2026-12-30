// Generated from the card store by `just card header`: notes go below the end marker.
//! Brazen Cannonade {3}{R}
//! Enchantment
//!
//! Whenever an attacking creature you control dies, this enchantment deals 2 damage to each
//! opponent.
//! Raid — At the beginning of each of your postcombat main phases, if you attacked this turn, exile
//! the top card of your library. Until end of combat on your next turn, you may play that card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_ATTACKER_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Attacking,
    ])),
);

pub static CARD: CardDef = Printed::BrazenCannonade
    .abilities(&[
        Ability::triggered(&YOUR_ATTACKER_DIES).effect(&Effect::DealDamage {
            to: Recipients::Players(each_opponent()),
            amount: Amount::Fixed(2),
        }),
        Ability::triggered(&Trigger::step(TurnStep::PostcombatMain, Players::You))
            .only_if(&Condition::AttackedThisTurn(you()))
            .effect(&sequence(&[
                exile(top_of_library(&you(), 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::ThroughNextCombat(&Players::You),
                    CastTerms::PLAIN.played(),
                ),
            ])),
    ])
    .flavor_words(&[FlavorWord::new(1, "Raid")])
    .card();
