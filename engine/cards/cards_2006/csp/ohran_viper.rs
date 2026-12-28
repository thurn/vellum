// Generated from the card store by `just card header`: notes go below the end marker.
//! Ohran Viper {1}{G}{G}
//! Snow Creature — Snake, 1/3
//!
//! Whenever this creature deals combat damage to a creature, destroy that creature at end of
//! combat.
//! Whenever this creature deals combat damage to a player, you may draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OhranViper
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE)
            .effect(&delay_with(2, Objects::TriggeredOn)),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&may(you(), &draw(you(), 1))),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&destroy(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Ohran Viper destroys the creature it damaged at end of combat")
                .interaction(&[Card::BalduvianBears])
                .battlefield(P0, &[Card::OhranViper])
                .battlefield(P1, &[Card::BalduvianBears])
                .actions(&[
                    ME.attacks_with(Card::OhranViper),
                    THEM.chooses(DecisionKind::Blocker, Card::BalduvianBears),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PostcombatMain,
                    },
                    THEM.has(Zone::Graveyard, Card::BalduvianBears, 1),
                ]),
        ];
}
