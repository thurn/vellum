// Generated from the card store by `just card header`: notes go below the end marker.
//! Trepanation Blade {3}
//! Artifact — Equipment
//!
//! Whenever equipped creature attacks, defending player reveals cards from the top of their library
//! until they reveal a land card. The creature gets +1/+0 until end of turn for each card revealed
//! this way. That player puts the revealed cards into their graveyard.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrepanationBlade
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&sequence(&[
            reveal_until_then(
                Players::DefendingPlayer,
                land(),
                &Revealed {
                    found: PutTo::Graveyard,
                    rest: LibraryRest::Graveyard,
                    matches: 1,
                },
            ),
            modify(
                that_card(),
                &[Modification::pt_by(
                    &Amount::Count(&Objects::Those),
                    &Amount::Fixed(0),
                    PtSigns::Plus,
                )],
                Duration::EndOfTurn,
            ),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .card();
