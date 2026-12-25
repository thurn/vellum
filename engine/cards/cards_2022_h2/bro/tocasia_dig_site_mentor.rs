// Generated from the card store by `just card header`: notes go below the end marker.
//! Tocasia, Dig Site Mentor {1}{G}{W}{U}
//! Legendary Creature — Human Artificer, 4/3
//!
//! Creatures you control have vigilance and "{T}: Surveil 1." (To surveil 1, look at the top card
//! of your library. You may put that card into your graveyard.)
//! {2}{G}{G}{W}{W}{U}{U}, Exile this card from your graveyard: Return any number of target artifact
//! cards with total mana value 10 or less from your graveyard to the battlefield. Activate only as
//! a sorcery.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TocasiaDigSiteMentor
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::VIGILANCE),
                Modification::grant(0),
            ],
        }),
        Ability::activated(Cost::of(
            mana("{2}{G}{G}{W}{W}{U}{U}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .as_a_sorcery()
        .in_graveyard()
        .target(
            &TargetSpec::up_to(
                u8::MAX,
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Owned(&Players::You)]),
            )
            .total_at_most(Stat::ManaValue, &Amount::Fixed(10)),
        )
        .effect(&return_to_battlefield(target())),
    ])
    .grants(&[Ability::activated(Cost::TAP).effect(&surveil(you(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
