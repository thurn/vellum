// Generated from the card store by `just card header`: notes go below the end marker.
//! Corpse Appraiser {U}{B}{R}
//! Creature — Vampire Rogue, 3/3
//!
//! When this creature enters, exile up to one target creature card from a graveyard. If a card is
//! put into exile this way, look at the top three cards of your library, then put one of those
//! cards into your hand and the rest into your graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EXILED: Objects = matching(&Objects::Those, Filter::InZone(Zone::Exile));

pub static CARD: CardDef = Printed::CorpseAppraiser
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            exile(target()),
            if_then(
                Condition::Compare(
                    Amount::Count(&EXILED),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &Effect::Dig {
                    player: you(),
                    library: None,
                    look: Amount::Fixed(3),
                    take: Taken::IntoHand(&Amount::Fixed(1)),
                    top: 0,
                    top_optional: false,
                    rest: LibraryRest::Graveyard,
                },
            ),
        ]))])
    .card();
