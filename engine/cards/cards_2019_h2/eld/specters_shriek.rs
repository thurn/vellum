// Generated from the card store by `just card header`: notes go below the end marker.
//! Specter's Shriek {B}
//! Sorcery
//!
//! Target opponent reveals their hand. You may choose a nonland card from it. If you do, that
//! player exiles that card. If a nonblack card is exiled this way, exile a card from your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONBLACK_EXILED: Objects = Objects::Matching(
    &Objects::ExiledThisWay,
    Filter::Not(&Filter::Colors(Colors::BLACK)),
);

pub static CARD: CardDef = Printed::SpectersShriek
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&target_player())),
            may_choose(
                you(),
                cards_in(Zone::Hand, &target_player(), nonland()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile(those()),
            if_then(
                exists(&NONBLACK_EXILED),
                &sequence(&[
                    choose(
                        you(),
                        cards_in(Zone::Hand, &you(), Filter::Any),
                        Prompt::new(Purpose::Choose)
                            .most(1)
                            .places(Place::Exile, Place::None),
                    ),
                    exile(those()),
                ]),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
