// Generated from the card store by `just card header`: notes go below the end marker.
//! Princess Yue {2}{U}
//! Legendary Creature — Human Noble Ally, 3/2
//!
//! When Princess Yue dies, if she was a nonland creature, return this card to the battlefield
//! tapped under your control. She's a land named Moon. She gains "{T}: Add {C}." (She's still
//! legendary.)
//! {T}: Scry 2.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The land she returns as, which keeps the abilities printed on the card.
static MOON: PutOnto = PutOnto {
    tapped: true,
    changed: &[
        Modification::SetTypes(Types::LAND),
        Modification::SetName("Moon"),
        Modification::grant(0),
    ],
    ..onto_battlefield_under(Objects::TriggeredOnIn(Zone::Graveyard), Players::You)
};

pub static CARD: CardDef = Printed::PrincessYue
    .abilities(&[
        Ability::triggered(&Trigger::DIES)
            .only_if(&Condition::Is(
                Objects::TriggeredOn,
                Filter::All(&[creature(), Filter::Not(&Filter::Types(Types::LAND))]),
            ))
            .effect(&put_onto_battlefield(&MOON)),
        Ability::activated(Cost::TAP).effect(&scry(you(), 2)),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 1))])
    .wordings(&[Wording::of(0).refers(&[(2, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const YUE: &str = Card::PrincessYue;
    const SHOCK: &str = Card::Shock;
    const TREASON: &str = Card::ActOfTreason;
    const CREMATE: &str = Card::Cremate;
    const EDICT: &str = Card::DiabolicEdict;
    const MIRROR: &str = Card::MirageMirror;
    const RAIN: &str = Card::StoneRain;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Yue returns tapped as a land that makes colorless mana")
            .interaction(&[SHOCK])
            .battlefield(P0, &[YUE, Card::Mountain])
            .hand(P0, &[SHOCK, Prop::Equipment, Prop::Equipment])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                ME.casts(SHOCK),
                ME.targets(YUE),
                Resolve,
                stack(1),
                Resolve,
                ME.controls(YUE, 1),
                ME.tapped(YUE, 1),
                ME.creature(YUE, false),
                advance_to(3, TurnStep::PrecombatMain),
                // The Mountain pays for one and Moon for the other.
                ME.casts(Prop::Equipment),
                Resolve,
                ME.casts(Prop::Equipment),
                Resolve,
                ME.tapped(YUE, 1),
                ME.controls(Prop::Equipment, 2),
            ]),
        Scenario::new("An artifact that died as a copy of Yue returns as the same land")
            .interaction(&[EDICT, MIRROR, Card::IcyManipulator])
            .battlefield(
                P0,
                &[MIRROR, Card::Swamp, Card::Swamp, Card::Swamp, Card::Swamp],
            )
            .battlefield(P1, &[YUE])
            .hand(P0, &[EDICT, Card::IcyManipulator, Prop::Equipment])
            .library(P0, &[Card::Island; 4])
            .library(P1, &[Card::Island; 4])
            .actions(&[
                ME.activates(MIRROR, 0),
                ME.targets(YUE),
                Resolve,
                ME.casts(EDICT),
                ME.targets_player(ME),
                Resolve,
                Resolve,
                ME.controls(MIRROR, 1),
                ME.tapped(MIRROR, 1),
                ME.creature(MIRROR, false),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.done_attacking(),
                advance_to(3, TurnStep::PrecombatMain),
                // The four Swamps and the mana ability the copied one gave it pay for both.
                ME.casts(Card::IcyManipulator),
                Resolve,
                ME.casts(Prop::Equipment),
                Resolve,
                ME.tapped(MIRROR, 1),
                ME.controls(Prop::Equipment, 1),
            ]),
        // The subtypes that go with a card type leave with it (see CR 205.1a).
        Scenario::new("The land Yue returns as has none of her creature types")
            .interaction(&[SHOCK])
            .battlefield(P0, &[YUE, Card::Mountain])
            .hand(P0, &[SHOCK])
            .actions(&[
                ME.casts(SHOCK),
                ME.targets(YUE),
                Resolve,
                Resolve,
                ME.creature(YUE, false),
                ME.has_subtype(YUE, Subtype::Human, false),
                ME.has_subtype(YUE, Subtype::Ally, false),
            ]),
        Scenario::new("The land Yue returns as doesn't return when it is destroyed")
            .interaction(&[SHOCK, RAIN])
            .battlefield(
                P0,
                &[
                    YUE,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[SHOCK, RAIN])
            .actions(&[
                ME.casts(SHOCK),
                ME.targets(YUE),
                Resolve,
                Resolve,
                ME.casts(RAIN),
                ME.targets(YUE),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, YUE, 1),
                ME.controls(YUE, 0),
            ]),
        Scenario::new("Yue returns to the player who controlled her as she died")
            .interaction(&[SHOCK, TREASON])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[YUE])
            .hand(P0, &[SHOCK, TREASON])
            .actions(&[
                ME.casts(TREASON),
                Resolve,
                ME.casts(SHOCK),
                ME.targets(YUE),
                Resolve,
                THEM.has(Zone::Graveyard, YUE, 1),
                Resolve,
                ME.controls(YUE, 1),
                THEM.controls(YUE, 0),
                ME.tapped(YUE, 1),
            ]),
        Scenario::new("Yue stays gone if her card left the graveyard first")
            .interaction(&[SHOCK, CREMATE])
            .battlefield(P0, &[YUE, Card::Mountain, Card::Swamp])
            .hand(P0, &[SHOCK, CREMATE])
            .actions(&[
                ME.casts(SHOCK),
                ME.targets(YUE),
                Resolve,
                ME.casts(CREMATE),
                ME.targets(YUE),
                Resolve,
                Resolve,
                stack(0),
                ME.has(Zone::Exile, YUE, 1),
                ME.controls(YUE, 0),
            ]),
    ];
}
