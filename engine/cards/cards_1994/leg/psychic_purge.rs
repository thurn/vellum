// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Purge {U}
//! Sorcery
//!
//! Psychic Purge deals 1 damage to any target.
//! When a spell or ability an opponent controls causes you to discard this card, that player loses
//! 5 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychicPurge
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::triggered(&Trigger::DISCARDED_BY_OPPONENT)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .effect(&lose_life(that_player(), 5)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PURGE: &str = Card::PsychicPurge;
    const ROT: &str = Card::MindRot;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Only the opponent who caused the discard loses 5 life")
                .interaction(&[ROT])
                .seats(3)
                .at(2, P1, TurnStep::PrecombatMain)
                .hand(P0, &[PURGE])
                .hand(P1, &[ROT])
                .battlefield(P1, &[Card::Swamp, Card::Swamp, Card::Swamp])
                .actions(&[
                    THEM.casts(ROT),
                    THEM.targets_player(ME),
                    Resolve,
                    Resolve,
                    ME.life(20),
                    THEM.life(15),
                    Player(P2).life(20),
                ]),
        ];
}
