// Generated from the card store by `just card header`: notes go below the end marker.
//! Stitcher Geralf {3}{U}{U}
//! Legendary Creature — Human Wizard, 3/4
//!
//! {2}{U}, {T}: Each player mills three cards. Exile up to two creature cards put into graveyards
//! this way. Create an X/X blue Zombie creature token, where X is the total power of the cards
//! exiled this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SizedTokens;

// Token printings as made by: Stitcher Geralf
static ZOMBIE: CardDef = Token::ZombieTokenUXXCreatureZombie
    .abilities(&[Ability::sized_by_x()])
    .card();
static SIZED_ZOMBIE: SizedTokens = SizedTokens {
    player: you(),
    token: &ZOMBIE,
    count: Amount::Fixed(1),
    size: Amount::Power(those()),
};

/// The creature cards this mill put into graveyards, of every player, that are still there.
const MILLED_CREATURES: Objects = matching(
    &Objects::Milled,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::InZone(Zone::Graveyard),
    ]),
);

pub static CARD: CardDef = Printed::StitcherGeralf
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::TAP])).effect(&sequence(&[
            mill(each_player(), 3),
            Effect::ChooseCards {
                player: you(),
                among: MILLED_CREATURES,
                count: Amount::Fixed(2),
                limit: PickLimit::UpTo,
                prompt: Prompt::new(Purpose::Choose),
            },
            exile(those()),
            Effect::CreateSizedTokens(&SIZED_ZOMBIE),
        ])),
    ])
    .card()
    .creating(&[&ZOMBIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
