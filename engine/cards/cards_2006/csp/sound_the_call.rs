// Generated from the card store by `just card header`: notes go below the end marker.
//! Sound the Call {2}{G}
//! Sorcery
//!
//! Create a 1/1 green Wolf creature token. It has "This token gets +1/+1 for each card named Sound
//! the Call in each graveyard."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each card named Sound the Call in each graveyard".
static CALLS: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::EachPlayer,
    Filter::Named(Card::SoundTheCall),
));

static WOLF: CardDef = unprinted_token(
    "Wolf Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Wolf]),
    Colors::GREEN,
    Some((1, 1)),
)
.abilities(&[Ability::static_ability(&LayerSpec {
    affected: Objects::This,
    condition: None,
    modifications: &[Modification::plus_pt_by(&CALLS, &CALLS)],
})])
.card();

pub static CARD: CardDef = Printed::SoundTheCall
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &WOLF, 1))])
    .card()
    .creating(&[&WOLF]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The spell is put into its owner's graveyard after the token is created, and then the
        // Wolf counts it.
        Scenario::new("Sound the Call's Wolf counts the card that made it")
            .battlefield(P0, &[Card::Forest; 3])
            .hand(P0, &[Card::SoundTheCall])
            .actions(&[
                ME.casts(Card::SoundTheCall),
                ME.token_pt("Wolf Token", 2, 2),
            ]),
        // "Each graveyard" is every player's, and only cards with the name count.
        Scenario::new("Sound the Call's Wolf counts every graveyard as cards leave it")
            .interaction(&[Card::TormodsCrypt])
            .battlefield(
                P0,
                &[Card::Forest, Card::Forest, Card::Forest, Card::TormodsCrypt],
            )
            .hand(P0, &[Card::SoundTheCall])
            .graveyard(P0, &[Card::Forest])
            .graveyard(P1, &[Card::SoundTheCall, Card::SoundTheCall, Prop::Sorcery])
            .actions(&[
                ME.casts(Card::SoundTheCall),
                Resolve,
                ME.token_pt("Wolf Token", 4, 4),
                ME.activates(Card::TormodsCrypt, 0),
                ME.targets_player(THEM),
                Resolve,
                ME.token_pt("Wolf Token", 2, 2),
            ]),
    ];
}
