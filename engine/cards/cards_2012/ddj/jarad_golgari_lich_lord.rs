// Generated from the card store by `just card header`: notes go below the end marker.
//! Jarad, Golgari Lich Lord {B}{B}{G}{G}
//! Legendary Creature — Zombie Elf, 2/2
//!
//! Jarad gets +1/+1 for each creature card in your graveyard.
//! {1}{B}{G}, Sacrifice another creature: Each opponent loses life equal to the sacrificed
//! creature's power.
//! Sacrifice a Swamp and a Forest: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JaradGolgariLichLord
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::CREATURE),
                )),
                PtSigns::Plus,
            )],
        }),
        Ability::activated(Cost::of(
            mana("{1}{B}{G}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .effect(&Effect::LoseLife {
            player: each_opponent(),
            amount: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
        }),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_one_of_each(&[
            Filter::Subtype(Subtype::Swamp),
            Filter::Subtype(Subtype::Forest),
        ])]))
        .in_graveyard()
        .effect(&return_to_hand(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JARAD: &str = Card::JaradGolgariLichLord;
    const TOMB: &str = Card::OvergrownTomb;

    pub const SCENARIOS: &[Scenario] = &[
        // The ruling says: "Even if one of the lands you sacrifice is both a Swamp and a Forest,
        // you have to sacrifice another land that is a Swamp or a Forest."
        Scenario::new("Jarad returns for a land that is both a Swamp and a Forest and a Forest")
            .interaction(&[TOMB])
            .battlefield(P0, &[TOMB, Card::Swamp, Card::Forest])
            .graveyard(P0, &[JARAD])
            .actions(&[
                ME.activates(JARAD, 2),
                ME.deciding(DecisionKind::ChooseObject, 3),
                ME.picks(TOMB),
                // Either kind may still be filled.
                ME.deciding(DecisionKind::ChooseObject, 2),
                ME.picks(Card::Forest),
                ME.has(Zone::Graveyard, TOMB, 1),
                ME.has(Zone::Graveyard, Card::Forest, 1),
                ME.controls(Card::Swamp, 1),
                Resolve,
                ME.has(Zone::Hand, JARAD, 1),
            ]),
    ];
}
