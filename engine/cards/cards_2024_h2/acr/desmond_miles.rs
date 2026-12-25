// Generated from the card store by `just card header`: notes go below the end marker.
//! Desmond Miles {1}{B}
//! Legendary Creature — Human Assassin, 1/3
//!
//! Menace
//! Desmond Miles gets +1/+0 for each other Assassin you control and each Assassin card in your
//! graveyard.
//! Whenever Desmond Miles deals combat damage to a player, surveil X, where X is the amount of
//! damage it dealt to that player.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OTHER_ASSASSINS: Amount = Amount::Count(&Objects::Other(&permanents(Filter::All(&[
    Filter::Subtype(Subtype::Assassin),
    yours(),
]))));
const BURIED_ASSASSINS: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::Subtype(Subtype::Assassin),
));
const BONUS: Amount = Amount::Sum(&OTHER_ASSASSINS, &BURIED_ASSASSINS);

pub static CARD: CardDef = Printed::DesmondMiles
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(&BONUS, &Amount::Fixed(0))],
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .where_x()
            .effect(&Effect::Surveil {
                player: you(),
                count: Amount::Carried,
            }),
    ])
    .card();
