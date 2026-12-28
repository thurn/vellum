// Generated from the card store by `just card header`: notes go below the end marker.
//! Hawkeye, Master Marksman {1}{R}
//! Legendary Creature — Human Archer Hero, 2/2
//!
//! Reach, first strike
//! Trick Arrows — Whenever Hawkeye becomes tapped, you may pay {1} up to three times. When you do,
//! choose up to that many —
//! • Net — Target creature can't block this turn.
//! • Explosive — Hawkeye deals 2 damage to target player.
//! • Boomerang — Discard a card, then draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODES: Modal = Modal::choose(
    ModeCount::up_to(&Amount::Carried, 3),
    &[
        Mode::new(
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        )
        .costed(ManaCost::NONE, Some("Net")),
        Mode::new(&deal_damage_to(target_player(), 2), &[TargetSpec::player()])
            .costed(ManaCost::NONE, Some("Explosive")),
        Mode::new(&sequence(&[discard(you(), 1), draw(you(), 1)]), &[])
            .costed(ManaCost::NONE, Some("Boomerang")),
    ],
);

pub static CARD: CardDef = Printed::HawkeyeMasterMarksman
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::REACH))
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&sequence(&[
            may_pay_up_to(you(), mana("{1}"), 3),
            reflexive_carrying(Condition::Did, 1, &Amount::ThatMany),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).choosing(&MODES),
    ])
    .flavor_words(&[FlavorWord::new(0, "Trick Arrows")])
    .card();
