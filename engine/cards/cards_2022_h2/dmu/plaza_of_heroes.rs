// Generated from the card store by `just card header`: notes go below the end marker.
//! Plaza of Heroes
//! Land
//!
//! {T}: Add {C}.
//! {T}: Add one mana of any color. Spend this mana only to cast a legendary spell.
//! {T}: Add one mana of any color among legendary permanents you control.
//! {3}, {T}, Exile this land: Target legendary creature gains hexproof and indestructible until end
//! of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_LEGENDS: Filter = Filter::All(&[
    Filter::Supertypes(Supertypes::LEGENDARY),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::PlazaOfHeroes
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::tap_for_mana(ManaSet::any_color(1)).spent_only(&ManaRestriction {
            cast: Filter::Supertypes(Supertypes::LEGENDARY),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
        Ability::mana_of(Cost::TAP, &[Term::colors_among(&YOUR_LEGENDS)]),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[CostPart::TAP, CostPart::This(CostAction::Exile)],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(
                Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Plaza of Heroes makes a color of a legendary permanent you control")
                .interaction(&[Card::LlanowarElves, Card::KingDarienXlviii])
                .hand(P0, &[Card::LlanowarElves])
                .battlefield(P0, &[Card::PlazaOfHeroes, Card::KingDarienXlviii])
                .actions(&[
                    ME.casts(Card::LlanowarElves),
                    Resolve,
                    ME.controls(Card::LlanowarElves, 1),
                ]),
        ];
}
