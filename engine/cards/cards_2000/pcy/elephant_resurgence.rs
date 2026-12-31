// Generated from the card store by `just card header`: notes go below the end marker.
//! Elephant Resurgence {1}{G}
//! Sorcery
//!
//! Each player creates a green Elephant creature token. Those creatures have "This token's power
//! and toughness are each equal to the number of creature cards in its controller's graveyard."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The creature cards in the graveyard of the token's controller.
const DEAD_CREATURES: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::Types(Types::CREATURE),
));

static ELEPHANT: CardDef = Token::ElephantToken
    .without_power_toughness()
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&DEAD_CREATURES, &DEAD_CREATURES)],
    })])
    .card();

pub static CARD: CardDef = Printed::ElephantResurgence
    .abilities(&[Ability::spell().effect(&for_each_player(
        each_player(),
        &create_tokens(that_player(), &ELEPHANT, 1),
    ))])
    .card()
    .creating(&[&ELEPHANT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;


    pub const SCENARIOS: &[Scenario] = &[
        // Dress Down leaves the token no ability and it has no size of its own, so it is 0/0
        // and dies (CR 704.5f), though the Elephant printing shows a 3/3.
        Scenario::new("without its ability the token dies")
            .interaction(&[Card::DressDown])
            .hand(P0, &[Card::ElephantResurgence])
            .battlefield(P0, &[Card::DressDown, Card::Forest, Card::Forest])
            .graveyard(P0, &[Card::GrizzlyBears])
            .actions(&[
                ME.casts(Card::ElephantResurgence),
                Resolve,
                ME.controls(Token::ElephantToken.name, 0),
            ]),
    ];
}
