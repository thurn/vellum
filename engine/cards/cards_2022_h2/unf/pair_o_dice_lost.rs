// Generated from the card store by `just card header`: notes go below the end marker.
//! Pair o' Dice Lost {3}{G}{G}
//! Instant
//!
//! Roll two six-sided dice. Return any number of cards with total mana value X or less from your
//! graveyard to your hand, where X is the total of those results. Exile Pair o' Dice Lost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Return any number of cards with total mana value X or less from your graveyard to your hand,
/// where X is the total of those results."
static RETURN_WITHIN_TOTAL: &[Effect] = &[
    choose_up_to_total(
        you(),
        cards_in(Zone::Graveyard, &you(), Filter::Any),
        u8::MAX,
        (Stat::ManaValue, &Amount::ThatMany),
        Prompt::new(Purpose::Choose).places(Place::Hand, Place::None),
    ),
    return_to_hand(those()),
];

pub static CARD: CardDef = Printed::PairODiceLost
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Choice(ChoiceEffect::RollGroup(GroupRoll {
            players: you(),
            count: Amount::Fixed(2),
            sides: 6,
            bonus: Amount::Fixed(0),
            highest_only: false,
            then: RETURN_WITHIN_TOTAL,
        })),
        exile(this()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DICE: &str = Card::PairODiceLost;
    const ANGEL: &str = Card::SerraAngel;
    const ELVES: &str = Card::LlanowarElves;
    const COUNTERSPELL: &str = Card::Counterspell;

    const SETUP: Scenario = Scenario::setup()
        .hand(P0, &[DICE])
        .battlefield(P0, &[Card::Forest; 5]);

    pub const SCENARIOS: &[Scenario] = &[
        // Neither die alone reaches Serra Angel's mana value, and nothing but a land card fits
        // beside it.
        SETUP
            .titled("Pair o' Dice Lost returns cards up to the sum of both dice")
            .interaction(&[ANGEL, ELVES])
            .graveyard(P0, &[ANGEL, ELVES, Card::Forest])
            .rolls(&[2, 3])
            .actions(&[
                ME.casts(DICE),
                Resolve,
                ME.picks_up_to(ANGEL),
                ME.picks_up_to(Card::Forest),
                ME.has(Zone::Hand, ANGEL, 1),
                ME.has(Zone::Hand, Card::Forest, 1),
                ME.has(Zone::Graveyard, ELVES, 1),
                ME.has(Zone::Exile, DICE, 1),
            ]),
        SETUP
            .titled("Pair o' Dice Lost leaves a card that would pass the total")
            .graveyard(P0, &[COUNTERSPELL, COUNTERSPELL])
            .rolls(&[1, 2])
            .actions(&[
                ME.casts(DICE),
                Resolve,
                ME.picks_up_to(COUNTERSPELL),
                ME.has(Zone::Hand, COUNTERSPELL, 1),
                ME.has(Zone::Graveyard, COUNTERSPELL, 1),
                ME.has(Zone::Exile, DICE, 1),
            ]),
    ];
}
