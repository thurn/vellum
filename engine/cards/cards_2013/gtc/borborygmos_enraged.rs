// Generated from the card store by `just card header`: notes go below the end marker.
//! Borborygmos Enraged {4}{R}{R}{G}{G}
//! Legendary Creature — Cyclops, 7/6
//!
//! Trample
//! Whenever Borborygmos Enraged deals combat damage to a player, reveal the top three cards of your
//! library. Put all land cards revealed this way into your hand and the rest into your graveyard.
//! Discard a land card: Borborygmos Enraged deals 3 damage to any target.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorborygmosEnraged
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(3),
            take: Taken::ChooseRevealed(&Choose {
                count: u8::MAX,
                up_to: false,
                filter: Filter::Types(Types::LAND),
                to: PutTo::Hand { reveal: false },
                different: None,
            }),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        }),
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Types(
            Types::LAND,
        ))]))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(3)),
    ])
    .card();
