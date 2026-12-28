// Generated from the card store by `just card header`: notes go below the end marker.
//! Grave Consequences {1}{B}
//! Instant
//!
//! Each player may exile any number of cards from their graveyard. Then each player loses 1 life
//! for each card in their graveyard.
//! Draw a card.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEIR_CARDS: Objects = cards_in(Zone::Graveyard, &that_player(), Filter::Any);

pub static CARD: CardDef = Printed::GraveConsequences
    .abilities(&[Ability::spell().effect(&sequence(&[
        for_each_player(
            each_player(),
            &sequence(&[
                choose_any_number(that_player(), THEIR_CARDS, Prompt::new(Purpose::Choose)),
                exile(those()),
            ]),
        ),
        for_each_player(
            each_player(),
            &Effect::LoseLife {
                player: that_player(),
                amount: Amount::Count(&THEIR_CARDS),
            },
        ),
        draw(you(), 1),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Grave Consequences costs life only for the cards a player leaves in the graveyard",
    )
    .hand(P0, &[Card::GraveConsequences])
    .battlefield(P0, &[Card::Swamp, Card::Swamp])
    .graveyard(P0, &[Prop::Vanilla])
    .graveyard(P1, &[Prop::Vanilla, Prop::GreenCreature])
    .actions(&[
        ME.casts(Card::GraveConsequences),
        Resolve,
        ME.picks_up_to(Prop::Vanilla),
        THEM.picks_up_to(Prop::Vanilla),
        THEM.done_picking(),
        ME.life(20),
        THEM.life(19),
        ME.has(Zone::Exile, Prop::Vanilla, 1),
        ME.has_cards(Zone::Hand, 1),
        THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
    ])];
}
