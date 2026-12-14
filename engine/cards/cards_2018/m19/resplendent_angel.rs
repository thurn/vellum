// Generated from the card store by `just card header`: notes go below the end marker.
//! Resplendent Angel {1}{W}{W}
//! Creature — Angel, 3/3
//!
//! Flying
//! At the beginning of each end step, if you gained 5 or more life this turn, create a 4/4 white
//! Angel creature token with flying and vigilance.
//! {3}{W}{W}{W}: Until end of turn, this creature gets +2/+2 and gains lifelink.
// End of the generated card header.

use crate::prelude::*;

static ANGEL: CardDef = Token::AngelToken
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .card();

pub static CARD: CardDef = Printed::ResplendentAngel
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&you_gained_life_at_least(5))
            .effect(&create_tokens(you(), &ANGEL, 1)),
        Ability::activated(Cost::mana(mana("{3}{W}{W}{W}"))).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&ANGEL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RESPLENDENT: &str = Card::ResplendentAngel;
    const TOKEN: &str = "Angel Token";
    const SWORDS: &str = Card::SwordsToPlowshares;
    const BOLT: &str = Card::LightningBolt;

    const FIVE_LIFE: &[&str] = &[
        Card::Plains,
        Card::Plains,
        RESPLENDENT,
        Prop::Vanilla,
        Prop::Flier,
    ];
    const FOUR_LIFE: &[&str] = &[
        Card::Plains,
        Card::Plains,
        RESPLENDENT,
        Prop::Vanilla,
        Prop::Vanilla,
    ];

    const fn opposing_turn(name: &'static str, battlefield: &'static [&'static str]) -> Scenario {
        Scenario::new(name)
            .at(2, P1, TurnStep::PrecombatMain)
            .interaction(&[SWORDS])
            .battlefield(P0, battlefield)
            .hand(P0, &[SWORDS, SWORDS])
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Two gains of five before the Angel enters make only one token")
            .interaction(&[SWORDS, BOLT])
            .battlefield(P0, &[Card::Plains; 5])
            .permanents(
                P0,
                &[Permanent::new(Prop::Flier).counters(CounterKind::PlusOne, 2); 2],
            )
            .hand(P0, &[SWORDS, SWORDS, RESPLENDENT])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT])
            .actions(&[
                ME.casts(SWORDS),
                Resolve,
                ME.casts(SWORDS),
                Resolve,
                ME.life(30),
                ME.casts(RESPLENDENT),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                ME.life(27),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(TOKEN, 1),
                stack(0),
            ]),
        opposing_turn(
            "Two gains totaling five make an Angel on the opponent's turn",
            FIVE_LIFE,
        )
        .actions(&[
            ME.casts(SWORDS),
            ME.targets(Prop::Vanilla),
            Resolve,
            ME.life(22),
            THEM.passes(),
            ME.casts(SWORDS),
            ME.targets(Prop::Flier),
            ME.life(25),
            advance_to(2, TurnStep::End),
            Resolve,
            ME.controls(TOKEN, 1),
            ME.token_pt(TOKEN, 4, 4),
            ME.colored(Zone::Battlefield, TOKEN, Colors::WHITE),
        ]),
        opposing_turn(
            "Four life is below Resplendent Angel's threshold",
            FOUR_LIFE,
        )
        .actions(&[
            ME.casts(SWORDS),
            ME.targets(Prop::Vanilla),
            Resolve,
            THEM.passes(),
            ME.casts(SWORDS),
            ME.targets(Prop::Vanilla),
            ME.life(24),
            advance_to(2, TurnStep::End),
            stack(0),
            ME.controls(TOKEN, 0),
        ]),
        Scenario::new("Five combat damage with lifelink makes a vigilant flying Angel")
            .battlefield(
                P0,
                &[
                    RESPLENDENT,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.activates(RESPLENDENT, 1),
                Resolve,
                ME.pt(RESPLENDENT, 5, 5),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(RESPLENDENT),
                advance_to(1, TurnStep::End),
                ME.life(25),
                THEM.life(15),
                Resolve,
                ME.token_pt(TOKEN, 4, 4),
                advance_to(2, TurnStep::BeginningOfCombat),
                ME.pt(RESPLENDENT, 3, 3),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.pt(RESPLENDENT, 3, 3),
                ME.passes(),
                ME.attacks_with(TOKEN),
                ME.done_attacking(),
                advance_to(3, TurnStep::End),
                ME.tapped(TOKEN, 0),
                THEM.life(11),
                stack(0),
            ]),
        Scenario::new("Life gained at the end step cannot trigger Resplendent Angel")
            .at(1, P0, TurnStep::PostcombatMain)
            .interaction(&[SWORDS])
            .battlefield(P0, &[Card::Plains, RESPLENDENT])
            .permanents(
                P0,
                &[Permanent::new(Prop::Flier).counters(CounterKind::PlusOne, 2)],
            )
            .hand(P0, &[SWORDS])
            .actions(&[
                advance_to(1, TurnStep::End),
                ME.casts(SWORDS),
                ME.targets(Prop::Flier),
                Resolve,
                ME.life(25),
                stack(0),
                ME.controls(TOKEN, 0),
            ]),
        Scenario::new("An opponent gaining five life makes no Angel")
            .at(2, P1, TurnStep::PostcombatMain)
            .interaction(&[SWORDS])
            .battlefield(P0, &[RESPLENDENT])
            .battlefield(P1, &[Card::Plains])
            .permanents(
                P1,
                &[Permanent::new(Prop::Flier).counters(CounterKind::PlusOne, 2)],
            )
            .hand(P1, &[SWORDS])
            .actions(&[
                THEM.casts(SWORDS),
                THEM.targets(Prop::Flier),
                Resolve,
                THEM.life(25),
                ME.life(20),
                advance_to(2, TurnStep::End),
                stack(0),
                ME.controls(TOKEN, 0),
            ]),
    ];
}
