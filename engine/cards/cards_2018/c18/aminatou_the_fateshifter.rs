// Generated from the card store by `just card header`: notes go below the end marker.
//! Aminatou, the Fateshifter {W}{U}{B}
//! Legendary Planeswalker — Aminatou, loyalty 3
//!
//! +1: Draw a card, then put a card from your hand on top of your library.
//! −1: Exile another target permanent you own, then return it to the battlefield under your
//! control.
//! −6: Choose left or right. Each player gains control of all nonland permanents other than
//! Aminatou controlled by the next player in the chosen direction.
//! Aminatou, the Fateshifter can be your commander.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AminatouTheFateshifter
    .abilities(&[
        Ability::activated(Cost::loyalty(1))
            .effect(&sequence(&[draw(you(), 1), put_back(you(), 1)])),
        Ability::activated(Cost::loyalty(-1))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Owned(&Players::You)).other())
            .effect(&sequence(&[
                exile(target()),
                put_onto_battlefield(&onto_battlefield_under(those(), you())),
            ])),
        Ability::activated(Cost::loyalty(-6))
            .effect(&one_of(&[rotate_nonlands(true), rotate_nonlands(false)])),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .wordings(&[
        Wording::of(0).joined(&[Join::Then]),
        Wording::of(1)
            .joined(&[Join::Then])
            .refers(&[(0, Reference::It)]),
    ])
    .card();
