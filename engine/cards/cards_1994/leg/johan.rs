// Generated from the card store by `just card header`: notes go below the end marker.
//! Johan {3}{R}{G}{W}
//! Legendary Creature — Human Wizard, 5/4
//!
//! At the beginning of combat on your turn, you may have Johan gain "Johan can't attack" until end
//! of combat. If you do, attacking doesn't cause creatures you control to tap this combat if Johan
//! is untapped.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Johan
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                may(
                    you(),
                    &change_rule(
                        &RuleChange {
                            players: Players::You,
                            what: Governed::Attack(this()),
                            when: When::Never,
                        },
                        Duration::EndOfCombat,
                    ),
                ),
                if_then(
                    if_you_do(),
                    &change_rule(
                        &RuleChange {
                            players: Players::You,
                            what: Governed::AttackingDoesntTap {
                                creatures: permanents(Filter::All(&[creature(), yours()])),
                                while_untapped: this(),
                            },
                            when: When::AsUsual,
                        },
                        Duration::EndOfCombat,
                    ),
                ),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
