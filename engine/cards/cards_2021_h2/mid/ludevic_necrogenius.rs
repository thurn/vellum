// Generated from the card store by `just card header`: notes go below the end marker.
//! Ludevic, Necrogenius {U}{B}
//! Legendary Creature — Human Wizard, 2/3
//!
//! Whenever Ludevic enters or attacks, mill a card.
//! {X}{U}{U}{B}{B}, Exile X creature cards from your graveyard: Transform Ludevic. X can't be 0.
//! Activate only as a sorcery.
//!
//! Olag, Ludevic's Hubris
//! Legendary Creature — Zombie, 4/4
//!
//! As this creature transforms into Olag, Ludevic's Hubris, it becomes a copy of a creature card
//! exiled with it, except its name is Olag, Ludevic's Hubris, it's 4/4, and it's a legendary blue
//! and black Zombie in addition to its other colors and types. Put a number of +1/+1 counters on
//! Olag equal to the number of creature cards exiled with it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Creature cards exiled with it".
const EXILED_CREATURES: Objects = matching(&exiled_with_this(), Filter::Types(Types::CREATURE));

pub static CARD: CardDef = card_with_shape(
    Card::LudevicNecrogenius,
    PrintedShape::LudevicNecrogenius,
    &[
        Printed::LudevicNecrogenius.abilities(&[
            when_enters(&mill(you(), 1)),
            whenever_attacks(&mill(you(), 1)).in_paragraph_before(),
            Ability::activated(Cost::of(
                mana("{X}{U}{U}{B}{B}"),
                &[CostPart::exile_x_from_graveyard(Filter::Types(
                    Types::CREATURE,
                ))],
            ))
            .x_not_zero()
            .as_a_sorcery()
            .effect(&transform(this())),
        ]),
        Printed::OlagLudevicsHubris
            .abilities(&[Ability::replacing(&Replacement::this_transforms(
                Rewrite::BecomeCopyOf {
                    of: EXILED_CREATURES,
                    except: ExceptIx::new(0),
                },
            ))
            .effect(&Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Count(&EXILED_CREATURES),
            })])
            .excepts(&[CopyException(&[
                CopyChange::Name("Olag, Ludevic's Hubris"),
                CopyChange::PowerToughness(4, 4),
                CopyChange::WithSupertypes(Supertypes::LEGENDARY),
                CopyChange::AddColors(vellum_card::ColorWords::new(
                    Colors::BLUE.union(Colors::BLACK),
                )),
                CopyChange::AddSubtype(Subtype::Zombie),
            ])]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LUDEVIC: &str = Card::LudevicNecrogenius;
    const BOARD: &[&str] = &[
        Card::LudevicNecrogenius,
        Card::Island,
        Card::Island,
        Card::Island,
        Card::Swamp,
        Card::Swamp,
        Card::Swamp,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Olag copies a creature card exiled with it and counts them all")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, BOARD)
            .graveyard(P0, &[Prop::GreenCreature, Prop::Vanilla])
            .actions(&[
                ME.activates(LUDEVIC, 2),
                ME.x(2),
                Resolve,
                ME.chooses(DecisionKind::ChooseObject, Prop::GreenCreature),
                ME.pt("Olag, Ludevic's Hubris", 6, 6),
            ]),
        // Olag is back face up, so the daybound it copies does not turn it over at night.
        Scenario::new("Olag that copies a daybound creature stays as it is at night")
            .interaction(&[Card::BanebladeScoundrel])
            .night()
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, BOARD)
            .graveyard(P0, &[Card::BanebladeScoundrel])
            .actions(&[
                ME.activates(LUDEVIC, 2),
                Resolve,
                ME.pt("Olag, Ludevic's Hubris", 5, 5),
            ]),
    ];
}
