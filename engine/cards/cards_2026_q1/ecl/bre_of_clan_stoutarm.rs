// Generated from the card store by `just card header`: notes go below the end marker.
//! Bre of Clan Stoutarm {2}{R}{W}
//! Legendary Creature — Giant Warrior, 4/4
//!
//! {1}{W}, {T}: Another target creature you control gains flying and lifelink until end of turn.
//! At the beginning of your end step, if you gained life this turn, exile cards from the top of
//! your library until you exile a nonland card. You may cast that card without paying its mana cost
//! if the spell's mana value is less than or equal to the amount of life you gained this turn.
//! Otherwise, put it into your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LIFE_GAINED_THIS_TURN: Amount =
    Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn);

pub static CARD: CardDef = Printed::BreOfClanStoutarm
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::FLYING.union(Keywords::LIFELINK),
                )],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::GainedLifeThisTurn(Players::You))
            .effect(&Effect::ExileUntil {
                player: Players::You,
                matching: ExileMatch::Card {
                    filter: nonland(),
                    below: None,
                },
                when_found: &Effect::Choice(ChoiceEffect::CastWithinOrHand {
                    card: Objects::Those,
                    ceiling: &LIFE_GAINED_THIS_TURN,
                }),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BRE: &str = Card::BreOfClanStoutarm;
    const SALVE: &str = Card::HealingSalve;
    const BEARS: &str = Card::GrizzlyBears;
    const BOLT: &str = Card::LightningBolt;
    const COLOSSUS: &str = Card::DarksteelColossus;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("declining an affordable offer puts the card into hand")
            .interaction(&[SALVE])
            .battlefield(P0, &[BRE, Card::Plains])
            .hand(P0, &[SALVE])
            .library(P0, &[Card::Mountain, BEARS])
            .actions(&[
                ME.casts(SALVE),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.targets_player(ME),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                ME.has(Zone::Exile, Card::Mountain, 1),
                ME.has(Zone::Hand, BEARS, 1),
                ME.controls(BEARS, 0),
            ]),
        Scenario::new("losing life after gaining still uses life gained this turn")
            .interaction(&[SALVE, BOLT])
            .battlefield(P0, &[BRE, Card::Plains, Card::Mountain])
            .hand(P0, &[SALVE, BOLT])
            .library(P0, &[BEARS])
            .actions(&[
                ME.casts(SALVE),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.targets_player(ME),
                Resolve,
                ME.casts(BOLT),
                ME.targets_player(ME),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, BEARS),
                Resolve,
                ME.controls(BEARS, 1),
                ME.life(20),
            ]),
        Scenario::new("a card above life gained goes straight to hand")
            .interaction(&[SALVE, COLOSSUS])
            .battlefield(P0, &[BRE, Card::Plains])
            .hand(P0, &[SALVE])
            .library(P0, &[COLOSSUS])
            .actions(&[
                ME.casts(SALVE),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.targets_player(ME),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Hand, COLOSSUS, 1),
            ]),
    ];
}
