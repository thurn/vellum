// Generated from the card store by `just card header`: notes go below the end marker.
//! Everflame Eidolon {1}{R}
//! Enchantment Creature — Spirit, 1/1
//!
//! Bestow {2}{R} (If you cast this card for its bestow cost, it's an Aura spell with enchant
//! creature. It becomes a creature again if it's not attached.)
//! {R}: This creature gets +1/+0 until end of turn. If it's an Aura, enchanted creature gets +1/+0
//! until end of turn instead.
//! Enchanted creature gets +1/+1.
// End of the generated card header.
// Provisional (unread 62def9994dd1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const FACE: Face = Printed::EverflameEidolon
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&if_else(
            Condition::Is(this(), Filter::Subtype(Subtype::Aura)),
            &modify(
                Objects::AttachedTo,
                &[Modification::ModifyPt(1, 0)],
                Duration::EndOfTurn,
            ),
            &modify(this(), &[Modification::ModifyPt(1, 0)], Duration::EndOfTurn),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::instead_if(0, "")])
    .casting(&[CastingOption::bestow(mana("{2}{R}"))]);

pub static CARD: CardDef = card(Card::EverflameEidolon, &[FACE, FACE.bestowed()]);
