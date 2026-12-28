// Generated from the card store by `just card header`: notes go below the end marker.
//! The Coming of Galactus {2}{B}{B}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I — Destroy up to one target nonland permanent.
//! II, III — Each opponent loses 2 life.
//! IV — Create Galactus, a legendary 16/16 black Elder Alien creature token with flying, trample,
//! and "Whenever Galactus attacks, destroy target land."
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Coming of Galactus
static GALACTUS: CardDef = Token::Galactus
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .card();

pub static CARD: CardDef = Printed::TheComingOfGalactus
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&destroy(target())),
        Ability::chapters::<2, 3>().effect(&lose_life(each_opponent(), 2)),
        Ability::chapter(4).effect(&create_tokens(you(), &GALACTUS, 1)),
    ])
    .card()
    .creating(&[&GALACTUS]);
