// Generated from the card store by `just card header`: notes go below the end marker.
//! Seasoned Pyromancer {1}{R}{R}
//! Creature — Human Shaman, 2/2
//!
//! When this creature enters, discard two cards, then draw two cards. For each nonland card
//! discarded this way, create a 1/1 red Elemental creature token.
//! {3}{R}{R}, Exile this card from your graveyard: Create two 1/1 red Elemental creature tokens.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Seasoned Pyromancer
static ELEMENTAL: CardDef = Token::ElementalTokenR11.card();

const NONLAND_DISCARDED: Objects = Objects::Matching(&Objects::Discarded, nonland());

pub static CARD: CardDef = Printed::SeasonedPyromancer
    .abilities(&[
        when_enters(&sequence(&[
            discard(you(), 2),
            with_saved_count(
                &Amount::Count(&NONLAND_DISCARDED),
                &sequence(&[
                    draw(you(), 2),
                    Effect::CreateTokens {
                        player: you(),
                        token: &ELEMENTAL,
                        count: Amount::Carried,
                        arrival: Arrival::NONE,
                    },
                ]),
            ),
        ])),
        Ability::activated(Cost::of(
            mana("{3}{R}{R}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .in_graveyard()
        .effect(&create_tokens(you(), &ELEMENTAL, 2)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[&ELEMENTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PYROMANCER: &str = Card::SeasonedPyromancer;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "Seasoned Pyromancer counts a revealed nonland shuffled into the library",
            )
            .interaction(&[Card::DarksteelColossus])
            .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .hand(P0, &[PYROMANCER, Card::DarksteelColossus, Prop::Vanilla])
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(PYROMANCER),
                Resolve,
                Resolve,
                ME.picks(Card::DarksteelColossus),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Card::DarksteelColossus, 0),
                ME.controls(Token::ElementalTokenR11.name, 2),
            ]),
        ];
}
