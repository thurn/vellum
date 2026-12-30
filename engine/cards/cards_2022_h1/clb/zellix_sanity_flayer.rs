// Generated from the card store by `just card header`: notes go below the end marker.
//! Zellix, Sanity Flayer {2}{U}
//! Legendary Creature — Horror, 2/3
//!
//! Hive Mind — Whenever a player mills one or more creature cards, you create a 1/1 black Horror
//! creature token.
//! {1}, {T}: Target player mills three cards.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HORROR: CardDef = Token::HorrorToken.card();

pub static CARD: CardDef = Printed::ZellixSanityFlayer
    .abilities(&[
        Ability::triggered(
            &const { Trigger::mills_batch_of(Players::EachPlayer, Filter::Types(Types::CREATURE)) },
        )
        .effect(&create_tokens(Players::You, &HORROR, 1)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 3)),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .wordings(&[Wording::of(0).says_you()])
    .flavor_words(&[FlavorWord::new(0, "Hive Mind")])
    .card()
    .creating(&[&HORROR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
