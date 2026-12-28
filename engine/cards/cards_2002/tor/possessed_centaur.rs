// Generated from the card store by `just card header`: notes go below the end marker.
//! Possessed Centaur {2}{G}{G}
//! Creature — Centaur Horror, 3/3
//!
//! Trample
//! Threshold — As long as there are seven or more cards in your graveyard, this creature gets
//! +1/+1, is black, and has "{2}{B}, {T}: Destroy target green creature."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::PossessedCentaur
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(THRESHOLD),
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::SetColors(Colors::BLACK),
            Modification::grant(0),
        ],
    })])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .grants(&[
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(Colors::GREEN),
            ])))
            .effect(&destroy(target())),
    ])
    .card();
