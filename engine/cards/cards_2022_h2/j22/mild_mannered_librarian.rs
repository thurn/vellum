// Generated from the card store by `just card header`: notes go below the end marker.
//! Mild-Mannered Librarian {G}
//! Creature — Human, 1/1
//!
//! {3}{G}: This creature becomes a Werewolf. Put two +1/+1 counters on it and you draw a card.
//! Activate only once.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MildManneredLibrarian
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{G}")))
        .effect(&sequence(&[
            modify(
                this(),
                &[Modification::SetSubtype(Subtype::Werewolf)],
                Duration::Indefinite,
            ),
            add_counters(this(), CounterKind::PlusOne, 2),
            draw(you(), 1),
        ]))
        .joined(&[vellum_card::Join::Stop, vellum_card::Join::And])
        .says_you()
        .activate_only_once()])
    .card();
