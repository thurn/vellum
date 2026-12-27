// Generated from the card store by `just card header`: notes go below the end marker.
//! Shaman of Forgotten Ways {2}{G}
//! Creature — Human Shaman, 2/3
//!
//! {T}: Add two mana in any combination of colors. Spend this mana only to cast creature spells.
//! Formidable — {9}{G}{G}, {T}: Each player's life total becomes the number of creatures they
//! control. Activate only if creatures you control have total power 8 or greater.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Players;

pub static CARD: CardDef = Printed::ShamanOfForgottenWays
    .abilities(&[
        Ability::mana_of(
            Cost::TAP,
            &[Term::each_of(
                (1 << ManaColor::White.index())
                    | (1 << ManaColor::Blue.index())
                    | (1 << ManaColor::Black.index())
                    | (1 << ManaColor::Red.index())
                    | (1 << ManaColor::Green.index()),
                2,
            )],
        )
        .spent_only(&ManaRestriction {
            cast: Filter::Types(Types::CREATURE),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
        Ability::activated(Cost::of(mana("{9}{G}{G}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Power(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(8),
            ))
            .effect(&for_each_player(
                each_player(),
                &set_life(
                    that_player(),
                    Amount::Count(&permanents_controlled_by(&Players::ThatPlayer, creature())),
                ),
            )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Formidable")])
    .card();
