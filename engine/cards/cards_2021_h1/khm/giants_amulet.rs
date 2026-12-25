// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant's Amulet {U}
//! Artifact — Equipment
//!
//! When this Equipment enters, you may pay {3}{U}. If you do, create a 4/4 blue Giant Wizard
//! creature token, then attach this Equipment to it.
//! Equipped creature gets +0/+1 and has "This creature has hexproof as long as it's untapped."(It
//! can't be the target of spells or abilities your opponents control.)
//! Equip {2}
// End of the generated card header.
// Provisional (unread 530c0aab5902, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Giant's Amulet
static GIANT_WIZARD: CardDef = Token::GiantWizardToken.card();

pub static CARD: CardDef = Printed::GiantsAmulet
    .abilities(&[
        when_enters(&sequence(&[
            may_pay(you(), mana("{3}{U}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    create_tokens(you(), &GIANT_WIZARD, 1),
                    attach(this(), those()),
                ]),
            ),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 1), Modification::grant(0)],
        }),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[
        Wording::of(0)
            .joined(&[Join::Stop, Join::Then])
            .refers(&[(1, Reference::Name), (2, Reference::It)]),
        Wording::of(1).refers(&[(2, Reference::It)]),
    ])
    .grants(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(this(), Filter::Not(&Filter::Tapped))),
        modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
    })])
    .card()
    .creating(&[&GIANT_WIZARD]);
