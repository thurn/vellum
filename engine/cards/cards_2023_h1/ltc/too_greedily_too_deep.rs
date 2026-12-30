// Generated from the card store by `just card header`: notes go below the end marker.
//! Too Greedily, Too Deep {5}{B}{R}
//! Sorcery
//!
//! Put target creature card from a graveyard onto the battlefield under your control. That creature
//! deals damage equal to its power to each other creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EACH_OTHER: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::OneOf(&those())),
]));
static TO_EACH_OTHER: Recipients = Recipients::Permanents(EACH_OTHER);

pub static CARD: CardDef = Printed::TooGreedilyTooDeep
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(creature()))
        .effect(&sequence(&[
            put_onto_battlefield(&onto_battlefield_under(target(), you())),
            damage_from(those(), &TO_EACH_OTHER, Amount::Power(those())),
        ]))])
    .card();
