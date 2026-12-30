// Generated from the card store by `just card header`: notes go below the end marker.
//! Nexos {1}{G}
//! Creature — Human Tyranid Advisor, 2/2
//!
//! Strategic Coordinator — Basic lands you control have "{T}: Add {C}{C}. Spend this mana only on
//! costs that contain {X}."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static COSTS_WITH_X: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[]),
    from: ZoneSet::ALL,
    also: AlsoPays::CostsWithX,
    rider: None,
};

pub static CARD: CardDef = Printed::Nexos
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Supertypes(Supertypes::BASIC),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(
        &[Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2)).spent_only(&COSTS_WITH_X)],
    )
    .flavor_words(&[FlavorWord::new(0, "Strategic Coordinator")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NEXOS: &str = Card::Nexos;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a basic land pays a cost with X with two colorless mana")
                .interaction(&[Card::Blaze])
                .battlefield(P0, &[NEXOS, Card::Forest, Card::Mountain])
                .hand(P0, &[Card::Blaze])
                .actions(&[
                    ME.casts(Card::Blaze),
                    ME.x(2),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(18),
                ]),
        ];
}
