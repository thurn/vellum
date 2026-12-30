// Generated from the card store by `just card header`: notes go below the end marker.
//! Dhalsim, Pliable Pacifist {2}{G}{W}
//! Legendary Creature — Human Monk, 1/3
//!
//! Reach
//! Teleport — Dhalsim, Pliable Pacifist has hexproof unless he's attacking.
//! Whenever a creature you control with reach attacks, untap it and it can't be blocked by
//! creatures with greater power this combat.
//! Fierce Punch — Whenever one or more creatures you control deal combat damage to a player, draw a
//! card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const REACHER_ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Keywords(Keywords::REACH),
    ])),
);

pub static CARD: CardDef = Printed::DhalsimPliablePacifist
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Not(&Condition::Is(
                Objects::This,
                Filter::Attacking,
            ))),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::triggered(&REACHER_ATTACKS).effect(&sequence(&[
            Effect::Untap(Objects::TriggeredOn),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BlockedBy {
                        attackers: Objects::TriggeredOn,
                        by: BlockedBy::GreaterPower,
                    },
                    when: When::AsUsual,
                },
                Duration::EndOfCombat,
            ),
        ])),
        Ability::triggered(
            &const { Trigger::combat_damage_batch(creature_you_control(), Players::EachPlayer) },
        )
        .effect(&draw(you(), 1)),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Teleport"),
        FlavorWord::new(2, "Fierce Punch"),
    ])
    .card();
