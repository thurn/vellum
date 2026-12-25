// Generated from the card store by `just card header`: notes go below the end marker.
//! Bramble Familiar {1}{G}
//! Creature — Elemental Raccoon, 2/2
//!
//! {T}: Add {G}.
//! {1}{G}, {T}, Discard a card: Return this creature to its owner's hand.
//!
//! Fetch Quest {5}{G}{G}
//! Sorcery — Adventure
//!
//! Mill seven cards. Then put a creature, enchantment, or land card from among the milled cards
//! onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BrambleFamiliar,
    PrintedShape::BrambleFamiliar,
    &[
        Printed::BrambleFamiliar.abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
            Ability::activated(Cost::of(
                mana("{1}{G}"),
                &[CostPart::TAP, CostPart::discard(Filter::Any)],
            ))
            .effect(&return_to_hand(this())),
        ]),
        Printed::FetchQuest.abilities(&[Ability::spell().effect(&sequence(&[
            mill(you(), 7),
            choose(
                you(),
                Objects::Matching(
                    &those(),
                    Filter::AnyOf(&[creature(), Filter::Types(Types::ENCHANTMENT), land()]),
                ),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ]))]),
    ],
);
