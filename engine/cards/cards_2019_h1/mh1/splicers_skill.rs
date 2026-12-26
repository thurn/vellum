// Generated from the card store by `just card header`: notes go below the end marker.
//! Splicer's Skill {2}{W}
//! Sorcery
//!
//! Create a 3/3 colorless Phyrexian Golem artifact creature token.
//! Splice onto instant or sorcery {3}{W} (As you cast an instant or sorcery spell, you may reveal
//! this card from your hand and pay its splice cost. If you do, add this card's effects to that
//! spell.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Splicer's Skill
static PHYREXIAN_GOLEM: CardDef = Token::PhyrexianGolemToken.card();

pub static CARD: CardDef = Printed::SplicersSkill
    .abilities(&[
        Ability::spell().effect(&create_tokens(you(), &PHYREXIAN_GOLEM, 1)),
        Ability::splice_onto(
            &Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            mana("{3}{W}"),
        ),
    ])
    .card()
    .creating(&[&PHYREXIAN_GOLEM]);
