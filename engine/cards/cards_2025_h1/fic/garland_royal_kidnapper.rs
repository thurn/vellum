// Generated from the card store by `just card header`: notes go below the end marker.
//! Garland, Royal Kidnapper {2}{U}{B}
//! Legendary Creature — Human Knight, 3/4
//!
//! When Garland enters, target opponent becomes the monarch.
//! Whenever an opponent becomes the monarch, gain control of target creature that player controls
//! for as long as they're the monarch.
//! Creatures you control but don't own get +2/+2 and can't be sacrificed.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOURS_BUT_NOT_OWNED: Filter = Filter::All(&[
    creature(),
    yours(),
    Filter::Not(&Filter::Owned(&Players::You)),
]);

pub static CARD: CardDef = Printed::GarlandRoyalKidnapper
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&become_monarch(target_player())),
        Ability::triggered(&Trigger::takes(
            PlayerDesignation::Monarch,
            Players::EachOpponent,
        ))
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&Players::ThatPlayer),
        ])))
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::WhileMonarch(&Players::ThatPlayer),
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(YOURS_BUT_NOT_OWNED),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::rule_change(&you_cant_sacrifice(YOURS_BUT_NOT_OWNED)),
    ])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GARLAND: &str = Card::GarlandRoyalKidnapper;
    /// "{3}{R}, {T}, Sacrifice Denethor: Target player becomes the monarch. Denethor deals 3 damage
    /// to any target."
    const DENETHOR: &str = Card::DenethorStoneSeer;
    const THEIRS: &str = Prop::Vanilla;
    const OTHER: &str = Prop::Flier;
    const MOUNTAIN: &str = Card::Mountain;

    const BASE: Scenario = Scenario::setup()
        .hand(P0, &[GARLAND])
        .battlefield(P0, &[Card::Island, Card::Island, Card::Swamp, Card::Swamp])
        .library(P0, &[Card::Island; 4])
        .library(P1, &[Card::Island; 4]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Garland takes a creature of the monarch it crowned")
            .battlefield(P1, &[THEIRS])
            .actions(&[
                ME.casts(GARLAND),
                Resolve,
                Resolve,
                THEM.designation(PlayerDesignation::Monarch, true),
                Resolve,
                ME.controls(THEIRS, 1),
                THEM.controls(THEIRS, 0),
            ]),
        // Three players: only the crowned opponent's creatures can be taken.
        Scenario::new("the creature goes back at once as another player takes the crown")
            .seats(3)
            .at(1, P0, TurnStep::PrecombatMain)
            .interaction(&[DENETHOR])
            .hand(P0, &[GARLAND])
            .battlefield(
                P0,
                &[
                    DENETHOR,
                    MOUNTAIN,
                    MOUNTAIN,
                    MOUNTAIN,
                    MOUNTAIN,
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[THEIRS])
            .battlefield(P2, &[OTHER])
            .actions(&[
                ME.casts(GARLAND),
                Resolve,
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                ME.controls(THEIRS, 1),
                ME.activates(DENETHOR, 1),
                ME.targets_player(Player(P2)),
                ME.targets_player(Player(P2)),
                Resolve,
                Player(P2).designation(PlayerDesignation::Monarch, true),
                THEM.controls(THEIRS, 1),
                Resolve,
                ME.controls(OTHER, 1),
                THEM.controls(THEIRS, 1),
            ]),
        // "While Garland's second ability is on the stack, if that opponent stops being the monarch
        // before it resolves, you won't gain control of the target creature at all."
        BASE.titled("nothing is taken once the opponent has lost the crown in response")
            .interaction(&[DENETHOR])
            .battlefield(
                P0,
                &[
                    DENETHOR,
                    MOUNTAIN,
                    MOUNTAIN,
                    MOUNTAIN,
                    MOUNTAIN,
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[THEIRS])
            .actions(&[
                ME.casts(GARLAND),
                Resolve,
                Resolve,
                stack(1),
                ME.activates(DENETHOR, 1),
                ME.targets_player(ME),
                ME.targets_player(THEM),
                Resolve,
                ME.designation(PlayerDesignation::Monarch, true),
                Resolve,
                stack(0),
                THEM.controls(THEIRS, 1),
            ]),
    ];
}
