// Generated from the card store by `just card header`: notes go below the end marker.
//! Garruk, Veiled Butcher {3}{B}{B}
//! Legendary Planeswalker — Garruk, loyalty 5
//!
//! If a creature an opponent controls would die, exile it instead.
//! +2: Up to one target creature gets -4/-1 until your next turn.
//! −2: Each player sacrifices a creature of their choice. If you sacrificed a creature this way,
//! create a 4/4 green Beast creature token with trample.
//! −3: Each opponent discards two cards. For each opponent who didn't discard two nonland cards
//! this way, you draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BEAST: CardDef = Token::BeastToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::GarrukVeiledButcher
    .abilities(&[
        Ability::replacing(&Replacement::put_into(
            &Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
                Filter::InZone(Zone::Battlefield),
            ]),
            Zone::Graveyard,
            Zone::Exile,
        )),
        Ability::loyalty(2)
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-4, -1)],
                Duration::UntilYourNextTurn,
            )),
        Ability::loyalty(-2).effect(&sequence(&[
            sacrifice_chosen(each_player(), creature(), 1),
            if_then(
                Condition::Compare(
                    Amount::ThoseOf(Players::You),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &create_tokens(you(), &BEAST, 1),
            ),
        ])),
        Ability::loyalty(-3).effect(&sequence(&[
            discard(each_opponent(), 2),
            for_each_player(
                Players::DidntDiscardCount {
                    filter: &Filter::Not(&Filter::Types(Types::LAND)),
                    count: 2,
                },
                &draw(you(), 1),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&BEAST]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GARRUK: &str = Card::GarrukVeiledButcher;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("You draw for the opponent who discards a land, and not for the other")
            .seats(3)
            .battlefield(P0, &[GARRUK])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .hand(P1, &[Card::Island, Prop::Vanilla])
            .hand(P2, &[Prop::Vanilla, Prop::Instant])
            .actions(&[
                ME.activates(GARRUK, 3),
                Resolve,
                THEM.picks(Card::Island),
                Player(P2).picks(Prop::Vanilla),
                ME.has_cards(Zone::Hand, 1),
                THEM.has_cards(Zone::Hand, 0),
                Player(P2).has_cards(Zone::Hand, 0),
            ]),
        Scenario::new("One nonland card is too few")
            .battlefield(P0, &[GARRUK])
            .library(P0, &[Card::Island, Card::Island])
            .hand(P1, &[Prop::Vanilla])
            .actions(&[
                ME.activates(GARRUK, 3),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
            ]),
    ];
}
