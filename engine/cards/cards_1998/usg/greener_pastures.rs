// Generated from the card store by `just card header`: notes go below the end marker.
//! Greener Pastures {2}{G}
//! Enchantment
//!
//! At the beginning of each player's upkeep, if that player controls more lands than each other
//! player, the player creates a 1/1 green Saproling creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Thallid
static SAPROLING: CardDef = Token::SaprolingToken.card();

const THEIR_LANDS: Amount = Amount::Count(&Objects::InZoneOf {
    zone: Zone::Battlefield,
    players: &Players::ThatPlayer,
    filter: Filter::Types(Types::LAND),
});

const YOUR_LANDS: Amount = Amount::Count(&Objects::InZoneOf {
    zone: Zone::Battlefield,
    players: &Players::You,
    filter: Filter::Types(Types::LAND),
});

pub static CARD: CardDef = Printed::GreenerPastures
    .abilities(&[Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
        .only_if(&Condition::Compare(
            THEIR_LANDS,
            Comparison::MoreThan,
            Amount::Most(
                Players::EachOther(&Players::ThatPlayer),
                &YOUR_LANDS,
            ),
        ))
        .effect(&create_tokens(that_player(), &SAPROLING, 1))])
    .card()
    .creating(&[&SAPROLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
