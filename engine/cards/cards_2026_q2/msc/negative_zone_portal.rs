// Generated from the card store by `just card header`: notes go below the end marker.
//! Negative Zone Portal {2}
//! Artifact
//!
//! {2}, {T}: Exile target card from an opponent's graveyard. If it's a creature card, draw a card.
//! At the beginning of your upkeep, if there are four or more creature cards exiled with this
//! artifact, flip a coin. If you lose the flip, sacrifice this artifact and return a card exiled
//! with it at random to its owner's hand.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FOUR_CREATURE_CARDS: Condition = Condition::Compare(
    Amount::Count(&Objects::Matching(
        &Objects::ExiledWithThis,
        Filter::Types(Types::CREATURE),
    )),
    Comparison::AtLeast,
    Amount::Fixed(4),
);

pub static CARD: CardDef = Printed::NegativeZonePortal
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Owned(&Players::EachOpponent),
            ))
            .effect(&sequence(&[
                exile_linked(target()),
                if_then(
                    Condition::Is(those(), Filter::Types(Types::CREATURE)),
                    &draw(you(), 1),
                ),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&FOUR_CREATURE_CARDS)
            .effect(&sequence(&[
                flip_coin(you()),
                if_then(
                    if_you_lose_the_flip(),
                    &sequence(&[
                        sacrifice(this()),
                        Effect::ChooseAtRandom(Objects::ExiledWithThis),
                        return_to_hand(those()),
                    ]),
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PORTAL: &str = Card::NegativeZonePortal;
    const CREATURE: &str = Prop::Vanilla;

    const FULL: Scenario = Scenario::new("a lost flip sacrifices the Portal and returns one card")
        .at(2, P1, TurnStep::PostcombatMain)
        .permanents(
            P0,
            &[Permanent::new(PORTAL).exiled_with(&[CREATURE, CREATURE, CREATURE, CREATURE])],
        )
        .library(P0, &[Card::Island; 3])
        .library(P1, &[Card::Island; 3]);

    pub const SCENARIOS: &[Scenario] = &[
        FULL.seed(2).actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.has(Zone::Graveyard, PORTAL, 1),
            ME.has(Zone::Hand, CREATURE, 1),
        ]),
        Scenario::new("a won flip keeps the Portal and its cards")
            .at(2, P1, TurnStep::PostcombatMain)
            .permanents(
                P0,
                &[Permanent::new(PORTAL).exiled_with(&[CREATURE, CREATURE, CREATURE, CREATURE])],
            )
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .seed(1)
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.controls(PORTAL, 1),
                ME.has(Zone::Exile, CREATURE, 4),
            ]),
        Scenario::new("three creature cards flip no coin")
            .at(2, P1, TurnStep::PostcombatMain)
            .permanents(
                P0,
                &[Permanent::new(PORTAL).exiled_with(&[CREATURE, CREATURE, CREATURE])],
            )
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                advance_to(3, TurnStep::Draw),
                ME.controls(PORTAL, 1),
                ME.has(Zone::Hand, CREATURE, 0),
            ]),
    ];
}
