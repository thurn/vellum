// Generated from the card store by `just card header`: notes go below the end marker.
//! Rukarumel, Biologist {W}{U}{B}{R}{G}
//! Legendary Creature — Human Wizard, 3/3
//!
//! As Rukarumel enters, choose a creature type.
//! Slivers you control and nontoken creatures you control are the chosen type in addition to their
//! other creature types. The same is true for creature spells you control and creature cards you
//! own that aren't on the battlefield.
//! {3}, {T}: Create a 1/1 colorless Sliver creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rukarumel, Biologist
static SLIVER: CardDef = Token::SliverToken.card();

/// Slivers you control and nontoken creatures you control, creature spells you control and
/// creature cards you own elsewhere. A token is on the battlefield only, so "nontoken creature"
/// takes in every creature spell and card.
const BECOME_THE_TYPE: Filter = Filter::All(&[
    yours(),
    Filter::AnyOf(&[
        Filter::All(&[
            Filter::Subtype(Subtype::Sliver),
            Filter::InZone(Zone::Battlefield),
        ]),
        Filter::All(&[creature(), Filter::Not(&Filter::Token)]),
    ]),
]);

pub static CARD: CardDef = Printed::RukarumelBiologist
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(BECOME_THE_TYPE),
            condition: None,
            modifications: &[Modification::Chosen {
                kind: ChosenKind::CreatureType,
                set: false,
            }],
        }),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &SLIVER,
            1,
        )),
    ])
    .card()
    .creating(&[&SLIVER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
