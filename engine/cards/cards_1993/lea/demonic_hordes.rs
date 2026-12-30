// Generated from the card store by `just card header`: notes go below the end marker.
//! Demonic Hordes {3}{B}{B}{B}
//! Creature — Demon, 5/5
//!
//! {T}: Destroy target land.
//! At the beginning of your upkeep, unless you pay {B}{B}{B}, tap this creature and sacrifice a
//! land of an opponent's choice.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Tap this creature and sacrifice a land of an opponent's choice".
static PENALTY: Effect = sequence(&[
    Effect::Tap(this()),
    choose_player_among(you(), &Filter::Whose(&Players::EachOpponent)),
    choose(
        Players::Chosen,
        permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ])),
        Prompt::new(Purpose::Choose).most(1),
    ),
    sacrifice(those()),
]);

pub static CARD: CardDef = Printed::DemonicHordes
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&destroy(target())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &PENALTY,
            you(),
            Cost::mana(mana("{B}{B}{B}")),
        )),
    ])
    .card();
