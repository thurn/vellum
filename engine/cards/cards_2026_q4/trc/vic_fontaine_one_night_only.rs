// Generated from the card store by `just card header`: notes go below the end marker.
//! Vic Fontaine, One Night Only {1}{R}{W}
//! Legendary Artifact Creature — Illusion Performer, 3/3
//!
//! Seek out — Whenever you draw your second card each turn, one or two target creatures each get
//! +2/+0 and gain lifelink until end of turn.
// End of the generated card header.
// Provisional (unread 8cafb853afa9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VicFontaineOneNightOnly
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
            .target(&TargetSpec::creature().range(1, 2))
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::LIFELINK),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Seek out")])
    .card();
