// Generated from the card store by `just card header`: notes go below the end marker.
//! Kamahl's Summons {3}{G}
//! Sorcery
//!
//! Each player may reveal any number of creature cards from their hand. Then each player creates a
//! 2/2 green Bear creature token for each card they revealed this way.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BEAR: CardDef = Token::BearToken.card();

pub static CARD: CardDef = Printed::KamahlsSummons
    .abilities(&[Ability::spell().effect(&sequence(&[
        for_each_player(
            each_player(),
            &may_choose_hidden(
                that_player(),
                cards_in(Zone::Hand, &that_player(), creature()),
                Prompt::new(Purpose::Look).most(u16::MAX),
            ),
        ),
        reveal(those()),
        // One event creates every Bear. A card in a hand has no controller but its owner
        // (CR 108.4a).
        for_each_object(
            those(),
            &create_tokens(controller_of(Objects::Each), &BEAR, 1),
        ),
    ]))])
    .card()
    .creating(&[&BEAR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SUMMONS: &str = Card::KamahlsSummons;

    pub const SCENARIOS: &[Scenario] = &[
        // Each player reveals as many creature cards as they like and gets that many Bears.
        Scenario::new("Kamahl's Summons gives each player a Bear for each revealed creature")
            .battlefield(P0, &[Card::Forest; 4])
            .hand(P0, &[SUMMONS, Prop::Vanilla, Prop::Vanilla])
            .hand(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(SUMMONS),
                Resolve,
                ME.picks_up_to(Prop::Vanilla),
                ME.picks_up_to(Prop::Vanilla),
                THEM.picks_up_to(Prop::Vanilla),
                ME.controls(Token::BearToken.name, 2),
                THEM.controls(Token::BearToken.name, 1),
                ME.has_cards(Zone::Hand, 2),
            ]),
    ];
}
