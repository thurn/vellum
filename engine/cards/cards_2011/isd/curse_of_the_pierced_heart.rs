// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of the Pierced Heart {1}{R}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! At the beginning of enchanted player's upkeep, this Aura deals 1 damage to that player or a
//! planeswalker that player controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CurseOfThePiercedHeart
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::Enchanted)).effect(
            &deal_damage_to_player_or_planeswalker(Players::Enchanted, 1),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CURSE: &str = Card::CurseOfThePiercedHeart;
    const JACE: &str = Card::JaceBeleren;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the Curse's controller may damage the enchanted player's planeswalker")
                .interaction(&[JACE])
                .battlefield(P0, &[Card::Mountain, Card::Mountain])
                .permanents(
                    P1,
                    &[Permanent::new(JACE).counters(CounterKind::Loyalty, 3)],
                )
                .hand(P0, &[CURSE])
                .actions(&[
                    ME.casts(CURSE),
                    ME.targets_player(THEM),
                    Resolve,
                    advance_to(2, TurnStep::Upkeep),
                    Resolve,
                    ME.chooses(DecisionKind::ChooseObject, JACE),
                    THEM.counters(JACE, CounterKind::Loyalty, 2),
                    THEM.life(20),
                ]),
        ];
}
