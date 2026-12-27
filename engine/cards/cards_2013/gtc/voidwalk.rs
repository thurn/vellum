// Generated from the card store by `just card header`: notes go below the end marker.
//! Voidwalk {3}{U}
//! Sorcery
//!
//! Exile target creature. Return it to the battlefield under its owner's control at the beginning
//! of the next end step.
//! Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that
//! creature deals combat damage to a player, its controller may cast a copy of the encoded card
//! without paying its mana cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Voidwalk
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                exile(target()),
                delay_with(1, those()),
                cipher(),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
