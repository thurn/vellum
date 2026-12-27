// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightsnare {3}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You may choose a nonland card from it. If you do, that
//! player discards that card. If you don't, that player discards two cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Nightsnare
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            may_choose(
                you(),
                cards_in(Zone::Hand, &target_player(), Filter::Not(&land())),
                Prompt::new(Purpose::Choose).most(1),
            ),
            if_else(
                Condition::Did,
                &discard_cards(those()),
                &discard(target_player(), 2),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Nightsnare makes the opponent discard the chosen nonland card")
            .battlefield(P0, &[Card::Swamp; 4])
            .hand(P0, &[Card::Nightsnare])
            .hand(P1, &[Card::Forest, Card::RuneclawBear, Prop::Artifact])
            .actions(&[
                ME.casts(Card::Nightsnare),
                Resolve,
                ME.yes(),
                ME.picks(Card::RuneclawBear),
                THEM.has(Zone::Graveyard, Card::RuneclawBear, 1),
                THEM.has(Zone::Hand, Card::Forest, 1),
                THEM.has(Zone::Hand, Prop::Artifact, 1),
            ]),
        Scenario::new("Nightsnare makes the opponent discard two when you decline to choose")
            .battlefield(P0, &[Card::Swamp; 4])
            .hand(P0, &[Card::Nightsnare])
            .hand(P1, &[Card::Forest, Card::RuneclawBear, Card::Island])
            .actions(&[
                ME.casts(Card::Nightsnare),
                Resolve,
                ME.no(),
                THEM.picks(Card::Forest),
                THEM.picks(Card::Island),
                THEM.has(Zone::Graveyard, Card::Forest, 1),
                THEM.has(Zone::Graveyard, Card::Island, 1),
                THEM.has(Zone::Hand, Card::RuneclawBear, 1),
            ]),
        Scenario::new("Nightsnare makes the opponent discard two when they hold only lands")
            .battlefield(P0, &[Card::Swamp; 4])
            .hand(P0, &[Card::Nightsnare])
            .hand(P1, &[Card::Forest, Card::Island, Card::Plains])
            .actions(&[
                ME.casts(Card::Nightsnare),
                Resolve,
                THEM.picks(Card::Forest),
                THEM.picks(Card::Island),
                THEM.has(Zone::Graveyard, Card::Forest, 1),
                THEM.has(Zone::Graveyard, Card::Island, 1),
                THEM.has(Zone::Hand, Card::Plains, 1),
            ]),
        Scenario::new("Nightsnare can target an opponent other than the next seat")
            .seats(3)
            .battlefield(P0, &[Card::Swamp; 4])
            .hand(P0, &[Card::Nightsnare])
            .hand(P1, &[Card::RuneclawBear])
            .hand(P2, &[Card::Forest, Card::RuneclawBear])
            .actions(&[
                ME.casts(Card::Nightsnare),
                ME.targets_player(Player(P2)),
                Resolve,
                ME.yes(),
                Player(P2).has(Zone::Graveyard, Card::RuneclawBear, 1),
                THEM.has(Zone::Hand, Card::RuneclawBear, 1),
            ]),
    ];
}
