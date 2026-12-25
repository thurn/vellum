// Generated from the card store by `just card header`: notes go below the end marker.
//! The Misty Mountains Cold {2}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I, II, III, IV — Create a Treasure token. Then if you control four or more Treasures, sacrifice
//! this Saga. If you do, create a 6/6 red Dragon creature token with flying. (A Treasure token is
//! an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (unread 5b34b6e5a36d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Misty Mountains Cold
use crate::tokens::TREASURE;
static DRAGON: CardDef = Token::DragonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::TheMistyMountainsCold
    .abilities(&[Ability::chapters::<1, 4>()
        .joined(&[vellum_card::Join::StopThen, vellum_card::Join::Stop])
        .effect(&sequence(&[
            create_tokens(you(), &TREASURE, 1),
            if_then(
                Condition::Compare(
                    Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Treasure),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]))),
                    Comparison::AtLeast,
                    Amount::Fixed(4),
                ),
                &sacrifice(this()),
            ),
            if_then(Condition::Did, &create_tokens(you(), &DRAGON, 1)),
        ]))])
    .card()
    .creating(&[&TREASURE, &DRAGON]);
