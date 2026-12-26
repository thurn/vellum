// Generated from the card store by `just card header`: notes go below the end marker.
//! Geralf, Visionary Stitcher {2}{U}
//! Legendary Creature — Human Wizard, 1/4
//!
//! Zombies you control have flying.
//! {U}, {T}, Sacrifice another nontoken creature: Create an X/X blue Zombie creature token, where X
//! is the sacrificed creature's toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SizedTokens;

// Token printings as made by: Geralf, Visionary Stitcher
static ZOMBIE: CardDef = Token::ZombieTokenU
    .abilities(&[Ability::sized_by_x()])
    .card();
static SIZED_ZOMBIE: SizedTokens = SizedTokens {
    player: you(),
    token: &ZOMBIE,
    count: Amount::Fixed(1),
    size: Amount::Toughness(Objects::Paid(CostAction::Sacrifice)),
};

pub static CARD: CardDef = Printed::GeralfVisionaryStitcher
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Zombie),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::activated(Cost::of(
            mana("{U}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice_another(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Token),
                ])),
            ],
        ))
        .where_x()
        .effect(&Effect::CreateSizedTokens(&SIZED_ZOMBIE)),
    ])
    .card()
    .creating(&[&ZOMBIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GERALF: &str = Card::GeralfVisionaryStitcher;
    // A 0/2, so that its power would make another Zombie.
    const SACRIFICED: &str = Prop::ColorlessCreature;
    const ZOMBIE: &str = "Zombie Token";

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the Zombie is as large as the toughness of the creature sacrificed")
                .battlefield(P0, &[GERALF, SACRIFICED, Card::Island])
                .actions(&[
                    ME.activates(GERALF, 1),
                    ME.has(Zone::Graveyard, SACRIFICED, 1),
                    Resolve,
                    ME.controls(ZOMBIE, 1),
                    ME.token_pt(ZOMBIE, 2, 2),
                ]),
        ];
}
