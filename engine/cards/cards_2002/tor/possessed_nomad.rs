// Generated from the card store by `just card header`: notes go below the end marker.
//! Possessed Nomad {2}{W}{W}
//! Creature — Human Nomad Horror, 3/3
//!
//! Vigilance
//! Threshold — As long as there are seven or more cards in your graveyard, this creature gets
//! +1/+1, is black, and has "{2}{B}, {T}: Destroy target white creature."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::PossessedNomad
    .keywords(Keywords::VIGILANCE)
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
                Filter::Colors(Colors::WHITE),
            ])))
            .effect(&destroy(target())),
    ])
    .card();
