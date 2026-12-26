// Generated from the card store by `just card header`: notes go below the end marker.
//! Forsworn Paladin {B}
//! Creature — Human Knight, 1/1
//!
//! Menace
//! {1}{B}, {T}, Pay 1 life: Create a Treasure token.
//! {2}{B}: Target creature gets +2/+0 until end of turn. If mana from a Treasure was spent to
//! activate this ability, that creature also gains deathtouch until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::ForswornPaladin
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::TAP, CostPart::Life(1)],
        ))
        .effect(&create_tokens(you(), &TREASURE, 1)),
        Ability::activated(Cost::of(mana("{2}{B}"), &[]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(2, 0)],
                    Duration::EndOfTurn,
                ),
                if_then(
                    Condition::ActivationSpentFrom(Subtype::Treasure),
                    &modify(
                        target(),
                        &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                        Duration::EndOfTurn,
                    ),
                ),
            ])),
    ])
    .card()
    .creating(&[&TREASURE]);
