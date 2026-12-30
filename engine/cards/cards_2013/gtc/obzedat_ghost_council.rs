// Generated from the card store by `just card header`: notes go below the end marker.
//! Obzedat, Ghost Council {1}{W}{W}{B}{B}
//! Legendary Creature — Spirit Advisor, 5/5
//!
//! When Obzedat enters, target opponent loses 2 life and you gain 2 life.
//! At the beginning of your end step, you may exile Obzedat. If you do, return it to the
//! battlefield under its owner's control at the beginning of your next upkeep. It gains haste.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ObzedatGhostCouncil
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                lose_life(target_player(), 2),
                gain_life(you(), 2),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            may(you(), &exile(this())),
            if_then(if_you_do(), &delay_with(2, those())),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next()).effect(
            &sequence(&[
                return_to_battlefield(carried_object()),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
            ]),
        ),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OBZEDAT: &str = Card::ObzedatGhostCouncil;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Obzedat leaves at the end step after attacking")
                .battlefield(P0, &[OBZEDAT])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(OBZEDAT),
                    advance_to(1, TurnStep::End),
                    Resolve,
                    ME.yes(),
                    ME.has(Zone::Exile, OBZEDAT, 1),
                ]),
        ];
}
