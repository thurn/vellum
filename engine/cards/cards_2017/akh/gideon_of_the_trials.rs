// Generated from the card store by `just card header`: notes go below the end marker.
//! Gideon of the Trials {1}{W}{W}
//! Legendary Planeswalker — Gideon, loyalty 3
//!
//! +1: Until your next turn, prevent all damage target permanent would deal.
//! 0: Until end of turn, Gideon becomes a 4/4 Human Soldier creature with indestructible that's
//! still a planeswalker. Prevent all damage that would be dealt to him this turn.
//! 0: You get an emblem with "As long as you control a Gideon planeswalker, you can't lose the game
//! and your opponents can't win the game."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static EMBLEM: CardDef = card(
    "Gideon of the Trials Emblem",
    &[Face::EMPTY.abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::CANT_LOSE_GAME),
            when: When::AsUsual,
        })
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Gideon),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::Player(PlayerRules::CANT_WIN_GAME),
            when: When::AsUsual,
        })
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Gideon),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
    ])],
);

pub static CARD: CardDef = Printed::GideonOfTheTrials
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::permanent(Filter::Any))
            .effect(&prevent_all_damage_until_your_next_turn(
                Recipients::Permanents(target()),
                PreventSide::By,
            )),
        Ability::activated(Cost::loyalty(0)).effect(&sequence(&[
            modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                    Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Human),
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
        Ability::activated(Cost::loyalty(0)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&EMBLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GIDEON: &str = Card::GideonOfTheTrials;
    const BOLT: &str = Card::LightningBolt;

    const EMBLEM_SETUP: Scenario = Scenario::setup()
        .interaction(&[BOLT])
        .permanents(
            P0,
            &[Permanent::new(GIDEON).counters(CounterKind::Loyalty, 3)],
        )
        .hand(P1, &[BOLT, BOLT])
        .battlefield(P1, &[Card::Mountain; 2])
        .life(P0, 3);

    pub const SCENARIOS: &[Scenario] = &[
        EMBLEM_SETUP
            .titled("with a Gideon its controller can't lose the game at no life")
            .actions(&[
                ME.activates(GIDEON, 2),
                Resolve,
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                Resolve,
                ME.life(0),
                stack(0),
            ]),
        EMBLEM_SETUP
            .titled("with no Gideon left the emblem does not stop the loss")
            .actions(&[
                ME.activates(GIDEON, 2),
                Resolve,
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets(GIDEON),
                Resolve,
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                wins(THEM),
            ]),
    ];
}
