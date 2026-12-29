// Generated from the card store by `just card header`: notes go below the end marker.
//! Great Hall of the Biblioplex
//! Land
//!
//! {T}: Add {C}.
//! {T}, Pay 1 life: Add one mana of any color. Spend this mana only to cast an instant or sorcery
//! spell.
//! {5}: If this land isn't a creature, it becomes a 2/4 Wizard creature with "Whenever you cast an
//! instant or sorcery spell, this creature gets +1/+0 until end of turn." It's still a land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INSTANTS_AND_SORCERIES: ManaRestriction = ManaRestriction {
    cast: instant_or_sorcery(),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef =
    Printed::GreatHallOfTheBiblioplex
        .abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
            Ability::mana(
                Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
                ManaSet::any_color(1),
            )
            .spent_only(&INSTANTS_AND_SORCERIES),
            Ability::activated(Cost::mana(mana("{5}"))).effect(&if_then(
                Condition::Not(&Condition::Is(this(), Filter::Types(Types::CREATURE))),
                &modify(
                    this(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(4)),
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddSubtype(Subtype::Wizard),
                        Modification::grant(0),
                    ],
                    Duration::Indefinite,
                ),
            )),
        ])
        .grants(&[
            Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
                &modify(this(), &[Modification::ModifyPt(1, 0)], Duration::EndOfTurn),
            ),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HALL: &str = Card::GreatHallOfTheBiblioplex;
    const BOLT: &str = Card::LightningBolt;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("Great Hall does not animate a second time")
            .interaction(&[BOLT])
            .battlefield(
                P0,
                &[
                    HALL, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                    MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                ],
            )
            .hand(P0, &[BOLT, BOLT])
            .actions(&[
                ME.activates(HALL, 2),
                Resolve,
                ME.pt(HALL, 2, 4),
                ME.activates(HALL, 2),
                Resolve,
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                ME.pt(HALL, 3, 4),
                Resolve,
                THEM.life(17),
            ])];
}
