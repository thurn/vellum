// Generated from the card store by `just card header`: notes go below the end marker.
//! Knight Rampager {4}{R}
//! Artifact Creature — Knight, 6/5
//!
//! Trample
//! Frenzied Rampage — At the beginning of combat on your turn, choose an opponent at random. This
//! creature attacks that player this combat if able.
//! When this creature dies, it deals 4 damage to target opponent chosen at random.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "This creature attacks that player this combat if able.", of the opponent just chosen.
static ATTACKS_THAT_PLAYER: RuleChange = RuleChange {
    players: Players::Chosen,
    what: Governed::AttacksPlayerIfAble(this()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::KnightRampager
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                Effect::Choice(ChoiceEffect::OpponentAtRandom {
                    not_attacked_last_combat: false,
                }),
                change_rule(&ATTACKS_THAT_PLAYER, Duration::EndOfCombat),
            ]),
        ),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::opponent().at_random())
            .effect(&deal_damage_to(target_player(), 4)),
    ])
    .flavor_words(&[FlavorWord::new(0, "Frenzied Rampage")])
    .card();
