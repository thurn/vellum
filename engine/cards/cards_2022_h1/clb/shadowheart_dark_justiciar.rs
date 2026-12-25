// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadowheart, Dark Justiciar {3}{B}
//! Legendary Creature — Human Elf Cleric, 3/4
//!
//! {1}{B}, {T}, Sacrifice another creature: Draw X cards, where X is that creature's power.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (unread 3efda50c9871, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShadowheartDarkJusticiar
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice_another(Filter::Types(Types::CREATURE)),
            ],
        ))
        .where_x()
        .effect(&Effect::Draw {
            player: you(),
            count: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
        }),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card();
