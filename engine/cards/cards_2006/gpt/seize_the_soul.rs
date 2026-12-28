// Generated from the card store by `just card header`: notes go below the end marker.
//! Seize the Soul {2}{B}{B}
//! Instant
//!
//! Destroy target nonwhite, nonblack creature. Create a 1/1 white Spirit creature token with
//! flying.
//! Haunt (When this spell card is put into a graveyard after resolving, exile it haunting target
//! creature.)
//! When the creature this card haunts dies, destroy target nonwhite, nonblack creature. Create a
//! 1/1 white Spirit creature token with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Seize the Soul
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

static NONWHITE_NONBLACK: TargetSpec = TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Colors(Colors::WHITE)),
        Filter::Not(&Filter::Colors(Colors::BLACK)),
    ]),
);

static DESTROY_AND_SPIRIT: Effect =
    sequence(&[destroy(target()), create_tokens(you(), &SPIRIT, 1)]);

pub static CARD: CardDef = Printed::SeizeTheSoul
    .abilities(&[
        Ability::spell()
            .target(&NONWHITE_NONBLACK)
            .effect(&DESTROY_AND_SPIRIT),
        Ability::haunt_spell(),
        Ability::triggered(&Trigger::HAUNTED_CREATURE_DIES)
            .in_zones(ZoneSet::EXILE)
            .target(&NONWHITE_NONBLACK)
            .effect(&DESTROY_AND_SPIRIT),
    ])
    .card()
    .creating(&[&SPIRIT]);
