// Generated from the card store by `just card header`: notes go below the end marker.
//! Tithing Blade {1}{B}
//! Artifact
//!
//! When this artifact enters, each opponent sacrifices a creature of their choice.
//! Craft with creature {4}{B} ({4}{B}, Exile this artifact, Exile a creature you control or a
//! creature card from your graveyard: Return this card transformed under its owner's control. Craft
//! only as a sorcery.)
//!
//! Consuming Sepulcher
//! Artifact
//!
//! At the beginning of your upkeep, each opponent loses 1 life and you gain 1 life.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TithingBlade,
    PrintedShape::TithingBlade,
    &[
        Printed::TithingBlade.abilities(&[
            when_enters(&sacrifice_chosen(each_opponent(), creature(), 1)),
            Ability::craft(Cost::of(
                mana("{4}{B}"),
                &CostPart::craft(Chosen::materials(creature(), Measure::Count(1))),
            )),
        ]),
        Printed::ConsumingSepulcher.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::You,
        ))
        .effect(&sequence(&[
            lose_life(each_opponent(), 1),
            gain_life(you(), 1),
        ]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BLADE: &str = Card::TithingBlade;
    const SEPULCHER: &str = "Consuming Sepulcher";
    const SW: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[
        // The material is a creature on the battlefield: craft takes it from either zone.
        Scenario::new("Tithing Blade crafts by exiling a creature its controller controls")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[BLADE, Prop::Vanilla, SW, SW, SW, SW, SW])
            .actions(&[
                ME.activates(BLADE, 1),
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                Resolve,
                ME.controls(SEPULCHER, 1),
                ME.controls(Prop::Vanilla, 0),
            ]),
        // One pick over both zones: the card in the graveyard is the material here, and the
        // creature on the battlefield stays.
        Scenario::new("Tithing Blade crafts with a card from the graveyard or a creature")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[BLADE, Prop::Vanilla, SW, SW, SW, SW, SW])
            .graveyard(P0, &[Prop::Instant, Prop::GreenCreature])
            .actions(&[
                ME.activates(BLADE, 1),
                ME.picks(Prop::GreenCreature),
                ME.has(Zone::Exile, Prop::GreenCreature, 1),
                Resolve,
                ME.controls(SEPULCHER, 1),
                ME.controls(Prop::Vanilla, 1),
            ]),
        // The same pick, taking the permanent.
        Scenario::new("Tithing Blade crafts with a creature and leaves the graveyard")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[BLADE, Prop::Vanilla, SW, SW, SW, SW, SW])
            .graveyard(P0, &[Prop::Instant, Prop::GreenCreature])
            .actions(&[
                ME.activates(BLADE, 1),
                ME.picks(Prop::Vanilla),
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                Resolve,
                ME.controls(SEPULCHER, 1),
                ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
            ]),
        // Every material is a card in the graveyard, among cards that are not materials.
        Scenario::new("Tithing Blade crafts with one of two creature cards in a full graveyard")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[BLADE, SW, SW, SW, SW, SW])
            .graveyard(
                P0,
                &[
                    Prop::Instant,
                    Prop::GreenCreature,
                    Prop::Sorcery,
                    Prop::Removal,
                    SW,
                    SW,
                    Prop::Vanilla,
                    Prop::Instant,
                    Prop::Sorcery,
                    SW,
                    Prop::Removal,
                    SW,
                ],
            )
            .actions(&[
                ME.activates(BLADE, 1),
                ME.picks(Prop::Vanilla),
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                Resolve,
                ME.controls(SEPULCHER, 1),
                ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
            ]),
        // Two of the three creatures are alike, and each of them can be picked.
        Scenario::new("Tithing Blade crafts with one of two creatures that are alike")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    BLADE,
                    Prop::Vanilla,
                    Prop::Vanilla,
                    Prop::GreenCreature,
                    SW,
                    SW,
                    SW,
                    SW,
                    SW,
                ],
            )
            .actions(&[
                ME.activates(BLADE, 1),
                ME.picks(Prop::Vanilla),
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                Resolve,
                ME.controls(SEPULCHER, 1),
                ME.controls(Prop::Vanilla, 1),
                ME.controls(Prop::GreenCreature, 1),
            ]),
        // The opponent's creature is not a material, so craft is not offered.
        Scenario::new("Tithing Blade cannot craft with no creature of its controller's")
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[BLADE, SW, SW, SW, SW, SW])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[SW])
            .actions(&[ME.can_activate(BLADE, false)]),
        // "Craft only as a sorcery."
        Scenario::new("Tithing Blade cannot craft during its controller's upkeep")
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[BLADE, SW, SW, SW, SW, SW])
            .graveyard(P0, &[Prop::Vanilla])
            .hand(P0, &[Prop::FlashCreature])
            .actions(&[ME.can_activate(BLADE, false)]),
        Scenario::new("Consuming Sepulcher drains each opponent at its controller's upkeep")
            .at(2, P1, TurnStep::End)
            .permanents(P0, &[Permanent::new(BLADE).transformed()])
            .actions(&[advance_to(3, TurnStep::Draw), ME.life(21), THEM.life(19)]),
        // The costs were paid, so Stifle leaves both cards in exile.
        Scenario::new("Countering Tithing Blade's craft leaves it and its material in exile")
            .at(1, P0, TurnStep::PrecombatMain)
            .interaction(&[Card::Stifle])
            .battlefield(P0, &[BLADE, SW, SW, SW, SW, SW])
            .graveyard(P0, &[Prop::Vanilla])
            .battlefield(P1, &[Card::Island])
            .hand(P1, &[Card::Stifle])
            .actions(&[
                ME.activates(BLADE, 1),
                THEM.casts(Card::Stifle),
                stack(0),
                ME.has(Zone::Exile, BLADE, 1),
                ME.has(Zone::Exile, Prop::Vanilla, 1),
                ME.controls(SEPULCHER, 0),
            ]),
    ];
}
