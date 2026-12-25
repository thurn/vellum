// Generated from the card store by `just card header`: notes go below the end marker.
//! An Unexpected Party {2}{W}{W}
//! Enchantment
//!
//! As this enchantment enters, choose a creature type.
//! Creatures you control of the chosen type get +2/+2.
//!
//! At the Door {X}{2}{W}
//! Sorcery — Adventure
//!
//! Create X 2/2 red Dwarf creature tokens. (Then exile this card. You may cast the enchantment
//! later from exile.)
// End of the generated card header.
// Provisional (unread 9da27e509fa3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: An Unexpected Party // At the Door
static DWARF: CardDef = Token::DwarfToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::AnUnexpectedParty,
    PrintedShape::AnUnexpectedParty,
    &[
        Printed::AnUnexpectedParty.abilities(&[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
            Ability::static_ability(&LayerSpec {
                affected: permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Chosen(ChosenKind::CreatureType),
                ])),
                condition: None,
                modifications: &[Modification::ModifyPt(2, 2)],
            }),
        ]),
        Printed::AtTheDoor.abilities(&[Ability::spell().effect(&create_tokens_arriving(
            you(),
            &DWARF,
            Amount::X,
            Arrival::NONE,
        ))]),
    ],
)
.creating(&[&DWARF]);
