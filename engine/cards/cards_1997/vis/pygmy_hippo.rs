// Generated from the card store by `just card header`: notes go below the end marker.
//! Pygmy Hippo {G}{U}
//! Creature — Hippo, 2/2
//!
//! Whenever this creature attacks and isn't blocked, you may have defending player activate a mana
//! ability of each land they control and lose all unspent mana. If you do, this creature assigns no
//! combat damage this turn and at the beginning of your next main phase this turn, you add an
//! amount of {C} equal to the amount of mana that player lost this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PygmyHippo
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED).effect(&sequence(&[
            may(
                you(),
                &sequence(&[
                    Effect::Keyword(&activate_mana_ability_of_each(defending_player(), land())),
                    Effect::Keyword(&lose_unspent_mana(defending_player())),
                ]),
            ),
            if_then(
                if_you_do(),
                // The delayed ability comes first, since it reads the amount of mana lost.
                &sequence(&[
                    delay_carrying(1, that_many()),
                    change_rule(
                        &assigns_combat_damage(Objects::This, Assigns::Nothing),
                        Duration::EndOfTurn,
                    ),
                ]),
            ),
        ])),
        Ability::triggered(&Trigger::main_phase(Players::You).next_this_turn())
            .effect(&add_mana_of_kind(you(), ManaColor::Colorless, carried())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HIPPO: &str = Card::PygmyHippo;

    /// The Hippo attacks a player with one land, whose use XMage asks nothing about, and its ability resolves.
    const fn attacking(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[HIPPO])
            .battlefield(P1, &[Card::Forest])
    }

    pub const SCENARIOS: &[Scenario] = &[
        attacking("the mana that the defending player lost is added in the postcombat main phase")
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(HIPPO),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(1),
                Resolve,
                ME.yes(),
                THEM.mana(ManaColor::Green, 0),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                stack(1),
                Resolve,
                ME.mana(ManaColor::Colorless, 1),
            ]),
        attacking("a Hippo whose ability is declined deals its damage").actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(HIPPO),
            advance_to(1, TurnStep::DeclareBlockers),
            stack(1),
            Resolve,
            ME.no(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
            stack(0),
        ]),
    ];
}
