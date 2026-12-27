// Generated from the card store by `just card header`: notes go below the end marker.
//! Gideon Jura {3}{W}{W}
//! Legendary Planeswalker — Gideon, loyalty 6
//!
//! +2: During target opponent's next turn, creatures that player controls attack Gideon Jura if
//! able.
//! −2: Destroy target tapped creature.
//! 0: Until end of turn, Gideon Jura becomes a 6/6 Human Soldier creature that's still a
//! planeswalker. Prevent all damage that would be dealt to him this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GideonJura
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .target(&TargetSpec::opponent())
            .effect(&change_rule(
                &RuleChange {
                    players: target_player(),
                    what: Governed::PlayersCreaturesAttackPermanentIfAble(this()),
                    when: When::AsUsual,
                },
                Duration::DuringTheirNextTurn,
            )),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            ))
            .effect(&destroy(target())),
        Ability::activated(Cost::loyalty(0)).effect(&sequence(&[
            modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(6), &Amount::Fixed(6)),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::SetSubtype(Subtype::Human),
                    Modification::AddSubtype(Subtype::Soldier),
                ],
                Duration::EndOfTurn,
            ),
            prevent_damage(
                Recipients::Permanents(this()),
                Prevention::All,
                None,
                PreventSide::To,
                false,
            ),
        ])),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GIDEON: &str = Card::GideonJura;
    const BEAR: &str = Prop::GreenCreature;
    const GOBLIN: &str = Card::RagingGoblin;
    const WALL: &str = Card::WallOfWood;
    const DOWNFALL: &str = Card::HerosDownfall;
    const BASE: Scenario = Scenario::new("").battlefield(P0, &[GIDEON]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Gideon Jura makes the opponent's creature attack him")
            .battlefield(P1, &[BEAR])
            .actions(&[
                ME.activates(GIDEON, 0),
                advance_to(2, TurnStep::PostcombatMain),
                ME.has_loyalty(GIDEON, 6),
                ME.life(20),
            ]),
        BASE.titled("A haste creature arriving later must attack Gideon Jura")
            .interaction(&[GOBLIN])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[GOBLIN])
            .actions(&[
                ME.activates(GIDEON, 0),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(GOBLIN),
                Resolve,
                advance_to(2, TurnStep::PostcombatMain),
                ME.has_loyalty(GIDEON, 7),
                ME.life(20),
            ]),
        BASE.titled("A creature with defender need not attack Gideon Jura")
            .interaction(&[WALL])
            .battlefield(P1, &[WALL])
            .actions(&[
                ME.activates(GIDEON, 0),
                advance_to(2, TurnStep::PostcombatMain),
                ME.has_loyalty(GIDEON, 8),
            ]),
        BASE.titled("No creature must attack Gideon Jura once he has left")
            .interaction(&[DOWNFALL])
            .battlefield(P1, &[BEAR, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P1, &[DOWNFALL])
            .actions(&[
                ME.activates(GIDEON, 0),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(DOWNFALL),
                THEM.targets(GIDEON),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                THEM.controls(BEAR, 1),
            ]),
    ];
}
