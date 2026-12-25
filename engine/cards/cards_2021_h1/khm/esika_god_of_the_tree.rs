// Generated from the card store by `just card header`: notes go below the end marker.
//! Esika, God of the Tree {1}{G}{G}
//! Legendary Creature — God, 1/4
//!
//! Vigilance
//! {T}: Add one mana of any color.
//! Other legendary creatures you control have vigilance and "{T}: Add one mana of any color."
//!
//! The Prismatic Bridge {W}{U}{B}{R}{G}
//! Legendary Enchantment
//!
//! At the beginning of your upkeep, reveal cards from the top of your library until you reveal a
//! creature or planeswalker card. Put that card onto the battlefield and the rest on the bottom of
//! your library in a random order.
// End of the generated card header.
// Provisional (unread e6ab84440769, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::EsikaGodOfTheTree,
    PrintedShape::EsikaGodOfTheTree,
    &[
        Printed::EsikaGodOfTheTree
            .keywords(Keywords::VIGILANCE)
            .abilities(&[
                Ability::tap_for_mana(ManaSet::any_color(1)),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::Other(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Supertypes(Supertypes::LEGENDARY),
                    ]))),
                    condition: None,
                    modifications: &[
                        Modification::AddKeywords(Keywords::VIGILANCE),
                        Modification::grant(0),
                    ],
                }),
            ])
            .grants(&[Ability::tap_for_mana(ManaSet::any_color(1))]),
        Printed::ThePrismaticBridge
            .abilities(&[
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
                    &reveal_until_then(
                        you(),
                        Filter::AnyOf(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Types(Types::PLANESWALKER),
                        ]),
                        &Revealed {
                            found: PutTo::Battlefield { tapped: false },
                            rest: LibraryRest::Bottom(LibraryOrder::Random),
                            matches: 1,
                        },
                    ),
                ),
            ])
            .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])]),
    ],
);
