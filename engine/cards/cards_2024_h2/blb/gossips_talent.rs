// Generated from the card store by `just card header`: notes go below the end marker.
//! Gossip's Talent {1}{U}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! Whenever a creature you control enters, surveil 1.
//! {1}{U}: Level 2
//! Whenever you attack, target attacking creature with power 3 or less can't be blocked this turn.
//! {3}{U}: Level 3
//! Whenever a creature you control deals combat damage to a player, you may exile it, then return
//! it to the battlefield under its owner's control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::GossipsTalent
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::A(creature_you_control()),
        ))
        .effect(&surveil(you(), 1)),
        Ability::level(2, Cost::mana(mana("{1}{U}"))),
        Ability::triggered(&Trigger::attack(Players::You))
            .at_class_level(2)
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Attacking,
                power_at_most(3),
            ])))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
        Ability::level(3, Cost::mana(mana("{3}{U}"))),
        Ability::triggered(&Trigger::deals_damage_to(
            Subject::A(creature_you_control()),
            Players::EachPlayer,
            true,
        ))
        .at_class_level(3)
        .effect(&may(
            you(),
            &sequence(&[exile(Objects::TriggeredOn), return_to_battlefield(those())]),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
