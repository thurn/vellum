// Generated from the card store by `just card header`: notes go below the end marker.
//! Rashmi and Ragavan {1}{G}{U}{R}
//! Legendary Creature — Elf Monkey, 2/4
//!
//! Whenever you cast your first spell during each of your turns, exile the top card of target
//! opponent's library and create a Treasure token. Then you may cast the exiled card without paying
//! its mana cost if it's a spell with mana value less than the number of artifacts you control. If
//! you don't cast it this way, you may cast it this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

const ARTIFACTS_YOU_CONTROL: Objects =
    permanents(Filter::All(&[Filter::Types(Types::ARTIFACT), yours()]));

pub static CARD: CardDef = Printed::RashmiAndRagavan
    .abilities(&[Ability::triggered(
        &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(1)),
    )
    .triggers_while(&Condition::TurnOf(Players::You))
    .target(&TargetSpec::opponent())
    .effect(&sequence(&[
        exile(top_of_library(&target_player(), 1)),
        create_tokens(you(), &TREASURE, 1),
        Effect::MayCast {
            player: Players::You,
            card: Objects::ExiledThisWay,
            terms: &CastTerms::FREE,
            free_below: Some(Amount::Count(&ARTIFACTS_YOU_CONTROL)),
            copy: false,
            any_number: false,
            face: CastFace::Up,
            within_x: false,
            instead: None,
        },
        if_then(
            Condition::Not(&Condition::Did),
            &permit_cast(
                you(),
                Objects::ExiledThisWay,
                Duration::EndOfTurn,
                CastTerms::PLAIN.worded_this_turn(),
            ),
        ),
    ]))])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RASHMI: &str = Card::RashmiAndRagavan;
    const BOLT: &str = Card::LightningBolt;
    const RING: &str = Card::SolRing;

    const TURN: Scenario = Scenario::new("rashmi")
        .interaction(&[BOLT, RING])
        .hand(P0, &[RING])
        .library(P1, &[BOLT, Card::Forest]);

    pub const SCENARIOS: &[Scenario] = &[
        // The Treasure and an artifact already there make two artifacts, more than the Bolt's 1.
        TURN.titled("A free cast that is declined leaves the card castable for its cost this turn")
            .battlefield(
                P0,
                &[RASHMI, Prop::Artifact, Card::Mountain, Card::Mountain],
            )
            .actions(&[
                ME.casts(RING),
                Resolve,
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                THEM.has(Zone::Exile, BOLT, 1),
                Resolve,
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
        // The Ring is still on the stack, so the Treasure is the only artifact, and 1 is not less
        // than 1.
        TURN.titled("A spell whose mana value equals the number of artifacts is not free")
            .battlefield(P0, &[RASHMI, Card::Mountain, Card::Mountain])
            .actions(&[
                ME.casts(RING),
                Resolve,
                Resolve,
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
    ];
}
