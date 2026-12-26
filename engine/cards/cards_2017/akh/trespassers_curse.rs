// Generated from the card store by `just card header`: notes go below the end marker.
//! Trespasser's Curse {1}{B}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Whenever a creature enchanted player controls enters, that player loses 1 life and you gain 1
//! life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrespassersCurse
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Enters,
                    vellum_card::Subject::A(creature()),
                )
                .whose(Players::Enchanted)
            },
        )
        .effect(&sequence(&[
            lose_life(that_player(), 1),
            gain_life(you(), 1),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CURSE: &str = Card::TrespassersCurse;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the Curse triggers on the enchanted player's creatures and no others")
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Island, Card::Island])
            .battlefield(P1, &[Card::Island; 2])
            .hand(P0, &[CURSE, Prop::Vanilla])
            .hand(P1, &[Card::Island, Prop::Vanilla])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                ME.casts(Prop::Vanilla),
                Resolve,
                stack(0),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.plays(Card::Island),
                stack(0),
                THEM.casts(Prop::Vanilla),
                Resolve,
                stack(1),
                Resolve,
                THEM.life(19),
                ME.life(21),
            ]),
        Scenario::new("the Curse on its controller has them lose 1 life and gain 1 life")
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Island, Card::Island])
            .hand(P0, &[CURSE, Prop::Vanilla])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(ME),
                Resolve,
                ME.casts(Prop::Vanilla),
                Resolve,
                stack(1),
                Resolve,
                ME.life(20),
                THEM.life(20),
            ]),
        Scenario::new("two creature tokens that enter together trigger the Curse twice")
            .interaction(&[Card::RaiseTheAlarm])
            .battlefield(P0, &[Card::Swamp; 2])
            .battlefield(P1, &[Card::Plains; 2])
            .hand(P0, &[CURSE])
            .hand(P1, &[Card::RaiseTheAlarm])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Card::RaiseTheAlarm),
                Resolve,
                stack(2),
                Resolve,
                Resolve,
                THEM.life(18),
                ME.life(22),
            ]),
        // The ability names the player it triggered for, not whom the Aura enchants as it resolves.
        Scenario::new("the enchanted player loses life though the Curse was destroyed in response")
            .interaction(&[Card::Disenchant])
            .battlefield(P0, &[Card::Swamp; 2])
            .battlefield(
                P1,
                &[Card::Island, Card::Island, Card::Plains, Card::Plains],
            )
            .hand(P0, &[CURSE])
            .hand(P1, &[Prop::Vanilla, Card::Disenchant])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Prop::Vanilla),
                Resolve,
                stack(1),
                THEM.casts(Card::Disenchant),
                // Its one target, the Curse, is chosen for them.
                Resolve,
                ME.has(Zone::Graveyard, CURSE, 1),
                Resolve,
                THEM.life(19),
                ME.life(21),
            ]),
        Scenario::new("the Curse ignores the creature of an opponent it does not enchant")
            .seats(3)
            .battlefield(P0, &[Card::Swamp; 2])
            .battlefield(P1, &[Card::Island; 2])
            .battlefield(P2, &[Card::Island; 2])
            .hand(P0, &[CURSE])
            .hand(P1, &[Prop::Vanilla])
            .hand(P2, &[Prop::Vanilla])
            .actions(&[
                ME.casts(CURSE),
                ME.targets_player(THEM),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Prop::Vanilla),
                Resolve,
                stack(1),
                Resolve,
                THEM.life(19),
                ME.life(21),
                advance_to(3, TurnStep::PrecombatMain),
                Player(P2).casts(Prop::Vanilla),
                Resolve,
                stack(0),
                Player(P2).life(20),
            ]),
    ];
}
