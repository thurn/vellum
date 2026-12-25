// Generated from the card store by `just card header`: notes go below the end marker.
//! Rivaz of the Claw {1}{B}{R}
//! Legendary Creature — Lizard Warlock, 3/3
//!
//! Menace
//! {T}: Add two mana in any combination of colors. Spend this mana only to cast Dragon creature
//! spells.
//! Once during each of your turns, you may cast a Dragon creature spell from your graveyard.
//! Whenever you cast a Dragon creature spell from your graveyard, it gains "When this creature
//! dies, exile it."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DRAGON_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Subtype(Subtype::Dragon),
]);
const OWNED_DRAGON_CREATURE: Filter = Filter::All(&[DRAGON_CREATURE, Filter::Owned(&Players::You)]);
const CASTS_FROM_GRAVEYARD: Trigger =
    Trigger::casts_from(Players::You, OWNED_DRAGON_CREATURE, Zone::Graveyard);

pub static CARD: CardDef = Printed::RivazOfTheClaw
    .keywords(Keywords::MENACE)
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
            cast: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Dragon),
            ]),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
        Ability::cast_from_graveyard_each_turn(&Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Dragon),
        ])),
        Ability::triggered(&CASTS_FROM_GRAVEYARD).effect(&modify(
            Objects::TriggeredOn,
            &[Modification::grant(0)],
            Duration::Indefinite,
        )),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DIES).effect(&exile(Objects::TriggeredOnIn(Zone::Graveyard)))
    ])
    .card();
