// Generated from the card store by `just card header`: notes go below the end marker.
//! Reaper's Scythe {2}{B}
//! Artifact — Equipment
//!
//! Job select
//! At the beginning of your end step, put a soul counter on this Equipment for each player who lost
//! life this turn.
//! Equipped creature gets +1/+1 for each soul counter on this Equipment and is an Assassin in
//! addition to its other types.
//! Death Sickle — Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HERO, job_select};

pub static CARD: CardDef = Printed::ReapersScythe
    .abilities(&[
        job_select(),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(
            &Effect::AddCounters {
                objects: this(),
                kind: CounterKind::Soul,
                count: Amount::PlayersWho(
                    Players::EachPlayer,
                    &Condition::LostLifeThisTurn(Players::You),
                ),
            },
        ),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::pt_by(
                    &Amount::Counters(Objects::This, CounterKind::Soul),
                    &Amount::Counters(Objects::This, CounterKind::Soul),
                    PtSigns::Plus,
                ),
                Modification::AddSubtype(Subtype::Assassin),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .flavor_words(&[FlavorWord::new(3, "Death Sickle")])
    .wordings(&[Wording::of(2).refers(&[(2, Reference::It)])])
    .card()
    .creating(&[&HERO]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCYTHE: &str = Card::ReapersScythe;
    const BOLT: &str = Card::LightningBolt;
    const SWORDS: &str = Card::SwordsToPlowshares;
    const BEARS: &str = Prop::GreenCreature;
    const ELK: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        // Player 0 loses 3 life and gains 2, and the third player loses none.
        Scenario::new("The Scythe counts each player who lost life, its controller included")
            .interaction(&[BOLT, SWORDS])
            .seats(3)
            .battlefield(
                P0,
                &[
                    SCYTHE,
                    BEARS,
                    ELK,
                    Card::Mountain,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[BOLT, SWORDS])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(ME),
                Resolve,
                ME.life(17),
                ME.casts(SWORDS),
                ME.targets(BEARS),
                Resolve,
                ME.life(19),
                // The Elk is the only target.
                ME.activates(SCYTHE, 3),
                Resolve,
                ME.has_subtype(ELK, Subtype::Assassin, true),
                ME.passes(),
                ME.attacks_with(ELK),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                THEM.life(18),
                Player(P2).life(20),
                ME.counters(SCYTHE, CounterKind::Soul, 2),
                ME.pt(ELK, 4, 3),
            ]),
    ];
}
