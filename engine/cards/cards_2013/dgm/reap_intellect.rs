// Generated from the card store by `just card header`: notes go below the end marker.
//! Reap Intellect {X}{2}{U}{B}
//! Sorcery
//!
//! Target opponent reveals their hand. You choose up to X nonland cards from it and exile them. For
//! each card exiled this way, search that player's graveyard, hand, and library for any number of
//! cards with the same name as that card and exile them. Then that player shuffles.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SEARCH: Effect = search_zones(
    you(),
    &target_player(),
    &[Zone::Graveyard, Zone::Hand, Zone::Library],
    Filter::SameNameAs(&those()),
    Found::Exile,
);

pub static CARD: CardDef = Printed::ReapIntellect
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            Effect::ChooseCards {
                player: you(),
                among: cards_in(Zone::Hand, &target_player(), nonland()),
                count: Amount::X,
                limit: PickLimit::UpTo,
                prompt: Prompt::new(Purpose::Choose),
            },
            exile(those()),
            if_else(Condition::Did, &SEARCH, &shuffle(target_player())),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REAP: &str = Card::ReapIntellect;
    const BEAR: &str = Prop::Vanilla;
    const INSTANT: &str = Prop::Instant;
    const BLUE: &str = Card::Island;
    const BLACK: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Reap Intellect searches for the name of each card it exiled")
                .hand(P0, &[REAP])
                .battlefield(P0, &[BLUE, BLUE, BLUE, BLACK, BLACK, BLACK])
                .hand(P1, &[BEAR, INSTANT])
                .graveyard(P1, &[BEAR])
                .library(P1, &[INSTANT, BLUE])
                .actions(&[
                    ME.casts(REAP),
                    ME.x(2),
                    Resolve,
                    ME.picks_up_to(BEAR),
                    ME.picks_up_to(INSTANT),
                    ME.picks_up_to(BEAR),
                    ME.picks_up_to(INSTANT),
                    THEM.has(Zone::Exile, BEAR, 2),
                    THEM.has(Zone::Exile, INSTANT, 2),
                    THEM.has(Zone::Hand, BEAR, 0),
                    THEM.has(Zone::Library, INSTANT, 0),
                ]),
        ];
}
