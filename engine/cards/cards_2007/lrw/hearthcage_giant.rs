// Generated from the card store by `just card header`: notes go below the end marker.
//! Hearthcage Giant {6}{R}{R}
//! Creature — Giant Warrior, 5/5
//!
//! When this creature enters, create two 3/1 red Elemental Shaman creature tokens.
//! Sacrifice an Elemental: Target Giant creature gets +3/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 170bc81e76f6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hearthcage Giant
static ELEMENTAL_SHAMAN: CardDef = Token::ElementalShamanToken.card();

pub static CARD: CardDef = Printed::HearthcageGiant
    .abilities(&[
        when_enters(&create_tokens(you(), &ELEMENTAL_SHAMAN, 2)),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
            Subtype::Elemental,
        ))]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Giant),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(3, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&ELEMENTAL_SHAMAN]);
