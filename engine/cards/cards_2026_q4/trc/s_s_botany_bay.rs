// Generated from the card store by `just card header`: notes go below the end marker.
//! S.S. Botany Bay {3}
//! Legendary Artifact — Spacecraft, 3/5
//!
//! {T}: Each opponent exiles a card from their graveyard. You may exile a card from your graveyard.
//! Station
//! 8+ | Flying
//! Whenever S.S. Botany Bay deals combat damage to a player, return each creature card you own
//! exiled with it to the battlefield.
// End of the generated card header.

use crate::prelude::*;

const EXILE_THEIRS: Effect = sequence(&[
    choose(
        that_player(),
        cards_in(Zone::Graveyard, &that_player(), Filter::Any),
        Prompt::new(Purpose::Choose)
            .most(1)
            .places(Place::Exile, Place::None),
    ),
    exile_linked(those()),
]);

pub static CARD: CardDef = Printed::SSBotanyBay
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[
            for_each_player(Players::EachOpponent, &EXILE_THEIRS),
            may_choose(
                you(),
                cards_in(Zone::Graveyard, &Players::You, Filter::Any),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile_linked(those()),
        ])),
        Ability::station(),
        Ability::static_ability(&LayerSpec::stationed::<8>(&[
            Modification::AddTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(5)),
            Modification::AddKeywords(Keywords::FLYING),
            Modification::grant(0),
        ])),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &return_to_battlefield(matching(
                &exiled_with_this(),
                Filter::All(&[creature(), Filter::Owned(&Players::You)]),
            )),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
