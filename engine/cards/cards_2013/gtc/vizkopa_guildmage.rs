// Generated from the card store by `just card header`: notes go below the end marker.
//! Vizkopa Guildmage {W}{B}
//! Creature — Human Wizard, 2/2
//!
//! {1}{W}{B}: Target creature gains lifelink until end of turn.
//! {1}{W}{B}: Whenever you gain life this turn, each opponent loses that much life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VizkopaGuildmage
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{W}{B}")))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::LIFELINK)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{1}{W}{B}"))).effect(&grant_trigger(2)),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE.until(Duration::EndOfTurn)).effect(
            &Effect::LoseLife {
                player: each_opponent(),
                amount: Amount::Carried,
            },
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GUILDMAGE: &str = Card::VizkopaGuildmage;
    const PLAINS: &str = Card::Plains;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[
        // The ruling: "if you activate the second ability twice, let those abilities resolve, then
        // gain 2 life, each opponent will lose a total of 4 life."
        Scenario::new("Two resolutions each make the opponent lose the life gained")
            .battlefield(
                P0,
                &[
                    GUILDMAGE, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, SWAMP, SWAMP, SWAMP, SWAMP,
                ],
            )
            .actions(&[
                ME.activates(GUILDMAGE, 1),
                Resolve,
                ME.activates(GUILDMAGE, 1),
                Resolve,
                ME.activates(GUILDMAGE, 0),
                Resolve,
                ME.passes(),
                ME.attacks_with(GUILDMAGE),
                advance_to(1, TurnStep::PostcombatMain),
                ME.life(22),
                THEM.life(14),
            ]),
    ];
}
