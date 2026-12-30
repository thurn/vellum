// Generated from the card store by `just card header`: notes go below the end marker.
//! Wildfire Devils {3}{R}
//! Creature — Devil, 4/2
//!
//! When this creature enters and at the beginning of your upkeep, choose a player at random. That
//! player exiles an instant or sorcery card from their graveyard. Copy that card. You may cast the
//! copy without paying its mana cost.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static COPY_FROM_A_RANDOM_GRAVEYARD: Effect = sequence(&[
    Effect::Choice(ChoiceEffect::PlayerAtRandom),
    choose(
        Players::Chosen,
        cards_in(Zone::Graveyard, &Players::Chosen, instant_or_sorcery()),
        Prompt::new(Purpose::Choose)
            .most(1)
            .places(Place::Exile, Place::None),
    ),
    exile(those()),
    may_cast_copy_free(you(), those()),
]);

pub static CARD: CardDef = Printed::WildfireDevils
    .abilities(&[
        when_enters(&COPY_FROM_A_RANDOM_GRAVEYARD),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&COPY_FROM_A_RANDOM_GRAVEYARD)
            .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DEVILS: &str = Card::WildfireDevils;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Wildfire Devils copies a card the opponent drawn at random exiles")
            .rolls(&[2])
            .hand(P0, &[DEVILS])
            .battlefield(P0, &[Card::Mountain; 4])
            .battlefield(P1, &[Prop::Vanilla])
            .graveyard(P1, &[Prop::Sorcery])
            .actions(&[
                ME.casts(DEVILS),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::CastOffer, Prop::Sorcery),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.controls(Prop::Vanilla, 0),
                THEM.has(Zone::Exile, Prop::Sorcery, 1),
            ]),
        Scenario::new("Wildfire Devils does nothing when the player drawn has no spell card")
            .rolls(&[1])
            .hand(P0, &[DEVILS])
            .battlefield(P0, &[Card::Mountain; 4])
            .graveyard(P1, &[Prop::Sorcery])
            .actions(&[
                ME.casts(DEVILS),
                Resolve,
                Resolve,
                stack(0),
                THEM.has(Zone::Graveyard, Prop::Sorcery, 1),
            ]),
    ];
}
