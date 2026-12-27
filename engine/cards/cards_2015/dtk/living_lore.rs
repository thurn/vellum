// Generated from the card store by `just card header`: notes go below the end marker.
//! Living Lore {3}{U}
//! Creature — Avatar, */*
//!
//! As this creature enters, exile an instant or sorcery card from your graveyard.
//! Living Lore's power and toughness are each equal to the exiled card's mana value.
//! Whenever this creature deals combat damage, you may sacrifice it. If you do, you may cast the
//! exiled card without paying its mana cost.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXILED_VALUE: Amount = Amount::ManaValue(Objects::ExiledWithThis);

pub static CARD: CardDef = Printed::LivingLore
    .abilities(&[
        Ability::replacing(&Replacement::exile_from_your_graveyard_as_enters(
            &Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        )),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[pt_are(&EXILED_VALUE, &EXILED_VALUE)],
        }),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE).effect(&sequence(&[
            may(you(), &sacrifice(Objects::TriggeredOn)),
            if_then(if_you_do(), &may_cast_free(you(), Objects::ExiledWithThis)),
        ])),
    ])
    .card();
