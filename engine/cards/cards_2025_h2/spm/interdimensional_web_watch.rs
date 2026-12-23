// Generated from the card store by `just card header`: notes go below the end marker.
//! Interdimensional Web Watch {4}
//! Artifact
//!
//! When this artifact enters, exile the top two cards of your library. Until the end of your next
//! turn, you may play those cards.
//! {T}: Add two mana in any combination of colors. Spend this mana only to cast spells from exile.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPELLS_FROM_EXILE: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::EXILE,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::InterdimensionalWebWatch
    .abilities(&[
        when_enters(&sequence(&[
            exile(top_of_library(&you(), 2)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
        Ability::mana_of(Cost::TAP, &[Term::each_of(0b1_1111, 2)]).spent_only(&SPELLS_FROM_EXILE),
    ])
    .card();
