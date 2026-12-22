// Generated from the card store by `just card header`: notes go below the end marker.
//! Origin Spellbomb {1}
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: Create a 1/1 colorless Myr artifact creature token.
//! When this artifact is put into a graveyard from the battlefield, you may pay {W}. If you do,
//! draw a card.
// End of the generated card header.
// Phase draft a20d668527fd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Origin Spellbomb
static MYR: CardDef = Token::MyrToken.card();

pub static CARD: CardDef = Printed::OriginSpellbomb
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&create_tokens(you(), &MYR, 1)),
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            may_pay(you(), mana("{W}")),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
    ])
    .card()
    .creating(&[&MYR]);
