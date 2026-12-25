// Generated from the card store by `just card header`: notes go below the end marker.
//! Erebos's Emissary {3}{B}
//! Enchantment Creature — Snake, 3/3
//!
//! Bestow {5}{B} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! Discard a creature card: This creature gets +2/+2 until end of turn. If this permanent is an
//! Aura, enchanted creature gets +2/+2 until end of turn instead.
//! Enchanted creature gets +3/+3.
// End of the generated card header.
// Provisional (unread 88d7b96d99b4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::ErebossEmissary
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Types(
            Types::CREATURE,
        ))]))
        .effect(&if_else(
            Condition::Is(this(), Filter::Subtype(Subtype::Aura)),
            &modify(
                Objects::AttachedTo,
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            &modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::instead_if(0, "")])
    .casting(&[CastingOption::bestow(mana("{5}{B}"))]);

pub static CARD: CardDef = card(Card::ErebossEmissary, &[FACE, FACE.bestowed()]);
