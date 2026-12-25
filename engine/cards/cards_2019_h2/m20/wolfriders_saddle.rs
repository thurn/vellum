// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolfrider's Saddle {3}{G}
//! Artifact — Equipment
//!
//! When this Equipment enters, create a 2/2 green Wolf creature token, then attach this Equipment
//! to it.
//! Equipped creature gets +1/+1 and can't be blocked by more than one creature.
//! Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread d5af186cb77e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Wolfrider's Saddle
static WOLF: CardDef = Token::WolfTokenG.card();

pub static CARD: CardDef = Printed::WolfridersSaddle
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &WOLF, 1),
            attach(this(), those()),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::rule_change(&blocked_by(Objects::AttachedTo, BlockedBy::AtMost(1)))
            .in_paragraph_before(),
        Ability::equip(mana("{3}")),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card()
    .creating(&[&WOLF]);
