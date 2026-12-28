// Generated from the card store by `just card header`: notes go below the end marker.
//! Transwarp Hub {2}{U}
//! Artifact — Spacecraft
//!
//! When this Spacecraft enters, mill five cards. You may put up to two artifact cards from among
//! them into your hand.
//! Station (Tap another creature you control: Put charge counters equal to its power on this
//! Spacecraft. Station only as a sorcery.)
//! 3+ | {T}: Target creature can't be blocked this turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TranswarpHub
    .abilities(&[
        when_enters(&sequence(&[
            mill(you(), 5),
            Effect::ChooseCards {
                player: you(),
                among: Objects::Matching(&those(), Filter::Types(Types::ARTIFACT)),
                count: Amount::Fixed(2),
                limit: vellum_card::PickLimit::UpTo,
                prompt: Prompt::new(Purpose::Look).places(Place::Hand, Place::None),
            },
            return_to_hand(those()),
        ])),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<3>(&[Modification::grant(0)])),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
