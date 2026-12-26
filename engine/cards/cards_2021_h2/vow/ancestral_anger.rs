// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancestral Anger {R}
//! Sorcery
//!
//! Target creature gains trample and gets +X/+0 until end of turn, where X is 1 plus the number of
//! cards named Ancestral Anger in your graveyard.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncestralAnger
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::TRAMPLE),
                    Modification::pt_by(
                        &Amount::Plus(
                            1,
                            &Amount::Count(&cards_in(
                                Zone::Graveyard,
                                &Players::You,
                                Filter::Named("Ancestral Anger"),
                            )),
                        ),
                        &Amount::Fixed(0),
                        PtSigns::Plus,
                    ),
                ],
                Duration::EndOfTurn,
            ),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();
