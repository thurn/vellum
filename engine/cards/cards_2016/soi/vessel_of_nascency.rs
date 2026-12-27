// Generated from the card store by `just card header`: notes go below the end marker.
//! Vessel of Nascency {G}
//! Enchantment
//!
//! {1}{G}, Sacrifice this enchantment: Reveal the top four cards of your library. You may put an
//! artifact, creature, enchantment, land, or planeswalker card from among them into your hand. Put
//! the rest into your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VesselOfNascency
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::SACRIFICE])).effect(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(4),
            take: Taken::ChooseRevealed(&Choose {
                count: 1,
                up_to: true,
                filter: Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Types(Types::LAND),
                    Filter::Types(Types::PLANESWALKER),
                ]),
                to: PutTo::Hand { reveal: false },
                different: None,
            }),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
