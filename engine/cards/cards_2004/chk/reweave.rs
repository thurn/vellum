// Generated from the card store by `just card header`: notes go below the end marker.
//! Reweave {5}{U}
//! Instant — Arcane
//!
//! Target permanent's controller sacrifices it. If the player does, they reveal cards from the top
//! of their library until they reveal a permanent card that shares a card type with the sacrificed
//! permanent, put that card onto the battlefield, then shuffle.
//! Splice onto Arcane {2}{U}{U} (As you cast an Arcane spell, you may reveal this card from your
//! hand and pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// The spells this splices onto.
static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::Reweave
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::Any))
            .effect(&sequence(&[
                sacrifice(target()),
                if_then(
                    Condition::Did,
                    &reveal_until_then(
                        controller_of(target()),
                        Filter::All(&[
                            Filter::Types(Types::PERMANENT),
                            Filter::SharesCardTypeWith(&target()),
                        ]),
                        &Revealed::new(PutTo::Battlefield { tapped: false }, LibraryRest::Shuffled),
                    ),
                ),
            ])),
        Ability::splice_onto(&ARCANE, mana("{2}{U}{U}")),
    ])
    .card();
