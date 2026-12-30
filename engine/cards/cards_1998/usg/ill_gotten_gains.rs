// Generated from the card store by `just card header`: notes go below the end marker.
//! Ill-Gotten Gains {2}{B}{B}
//! Sorcery
//!
//! Exile Ill-Gotten Gains. Each player discards their hand, then returns up to three cards from
//! their graveyard to their hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllGottenGains
    .abilities(&[Ability::spell().effect(&sequence(&[
        exile(this()),
        discard_cards(hand_of(&each_player())),
        for_each_player(
            each_player(),
            &Effect::ChooseCards {
                player: that_player(),
                among: cards_in(Zone::Graveyard, &that_player(), Filter::Any),
                count: Amount::Fixed(3),
                limit: PickLimit::UpTo,
                prompt: Prompt::new(Purpose::Choose),
            },
        ),
        return_to_hand(those()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // P1's graveyard is empty until the discard, so the card it gets back is the one it
        // discarded. Both players' picks come back.
        Scenario::new("Ill-Gotten Gains: discard first, then both return")
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::IllGottenGains])
            .graveyard(P0, &[Prop::Vanilla])
            .hand(P1, &[Prop::Flier])
            .actions(&[
                ME.casts(Card::IllGottenGains),
                Resolve,
                ME.picks_up_to(Prop::Vanilla),
                THEM.picks_up_to(Prop::Flier),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                THEM.has(Zone::Hand, Prop::Flier, 1),
                ME.has(Zone::Exile, Card::IllGottenGains, 1),
            ]),
    ];
}
