// Generated from the card store by `just card header`: notes go below the end marker.
//! White Tiger, Amulet Keeper {1}{G}
//! Legendary Creature — Human Hero, 3/1
//!
//! {3}{G}, Exile this card from your graveyard: Draw a card. You may put a land card from your hand
//! onto the battlefield.
// End of the generated card header.
// Provisional (unread 56da884335a9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhiteTigerAmuletKeeper
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}{G}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .in_graveyard()
    .effect(&sequence(&[
        draw(you(), 1),
        sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Types(Types::LAND)),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ]),
    ]))])
    .card();
