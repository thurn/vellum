// Generated from the card store by `just card header`: notes go below the end marker.
//! Krydle of Baldur's Gate {U}{B}
//! Legendary Creature — Human Elf Rogue, 1/3
//!
//! Whenever Krydle deals combat damage to a player, that player loses 1 life and mills a card, then
//! you gain 1 life and scry 1.
//! Whenever you attack, you may pay {2}. If you do, target creature can't be blocked this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrydleOfBaldursGate
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            lose_life(that_player(), 1),
            mill(that_player(), 1),
            gain_life(you(), 1),
            scry(you(), 1),
        ])),
        Ability::triggered(&Trigger::attack(Players::You))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                may_pay(you(), mana("{2}")),
                if_then(
                    if_you_do(),
                    &change_rule(
                        &RuleChange {
                            players: Players::You,
                            what: Governed::BeBlocked(target()),
                            when: When::AsUsual,
                        },
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
