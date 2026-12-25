// Generated from the card store by `just card header`: notes go below the end marker.
//! Mercurial Pretender {4}{U}
//! Creature — Shapeshifter, 0/0
//!
//! You may have this creature enter as a copy of a creature you control, except it has "{2}{U}{U}:
//! Return this creature to its owner's hand."
// End of the generated card header.
// Provisional (unread 994993d53536, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MercurialPretender
    .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
        &Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        Some(ExceptIx::new(0)),
    ))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::Name),
        (3, Reference::It),
    ])])
    .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
    .grants(&[Ability::activated(Cost::mana(mana("{2}{U}{U}"))).effect(&return_to_hand(this()))])
    .card();
