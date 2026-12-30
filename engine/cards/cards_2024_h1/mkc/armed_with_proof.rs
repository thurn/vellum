// Generated from the card store by `just card header`: notes go below the end marker.
//! Armed with Proof {2}{W}
//! Enchantment
//!
//! When this enchantment enters, investigate twice. (To investigate, create a Clue token. It's an
//! artifact with "{2}, Sacrifice this token: Draw a card.")
//! Clues you control are Equipment in addition to their other types and have "Equipped creature
//! gets +2/+0" and equip {2}.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

static INVESTIGATE_TWICE: KeywordEffect = KeywordEffect::Investigate {
    player: Players::You,
    count: 2,
    token: &CLUE,
};

pub static CARD: CardDef = Printed::ArmedWithProof
    .abilities(&[
        when_enters(&Effect::Keyword(&INVESTIGATE_TWICE)),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Subtype(Subtype::Clue),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[
                Modification::AddSubtype(Subtype::Equipment),
                Modification::grant(0),
                Modification::grant(1),
            ],
        }),
    ])
    .grants(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card()
    .creating(&[&CLUE]);
