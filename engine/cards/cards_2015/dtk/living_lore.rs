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

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Living Lore exiling Natural Connection gets its mana value as power and toughness",
    )
    .interaction(&[Card::NaturalConnection])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[Card::Island, Card::Island, Card::Island, Card::Island],
    )
    .hand(P0, &[Card::LivingLore])
    .graveyard(P0, &[Card::NaturalConnection])
    .library(P0, &[Card::Island; 20])
    .library(P1, &[Card::Island; 20])
    .actions(&[
        Action::cast(P0, Card::LivingLore),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::BeginningOfCombat,
        },
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::LivingLore,
            count: 1,
        }),
        Action::assert(Assertion::Pt {
            player: P0,
            card: Card::LivingLore,
            token: false,
            power: 3,
            toughness: 3,
        }),
    ])];
}
