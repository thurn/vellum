// Generated from the card store by `just card header`: notes go below the end marker.
//! Enchantment Alteration {U}
//! Instant
//!
//! Attach target Aura attached to a creature or land to another permanent of that type.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The permanent the targeted Aura is attached to.
const HOST: Objects = Objects::AttachedToOf(&target());

/// Every permanent but the one the Aura is on, that the Aura can enchant.
const ELSEWHERE: Filter = Filter::All(&[
    Filter::Not(&Filter::OneOf(&HOST)),
    enchantable_by_all(&target()),
]);

const fn move_to(among: Objects) -> [Effect; 2] {
    [
        choose(you(), among, Prompt::new(Purpose::Choose).most(1)),
        attach(target(), those()),
    ]
}

const TO_EITHER: Effect = sequence(&move_to(permanents(Filter::All(&[
    Filter::AnyOf(&[creature(), land()]),
    ELSEWHERE,
]))));
const TO_CREATURE: Effect = sequence(&move_to(permanents(Filter::All(&[creature(), ELSEWHERE]))));
const TO_LAND: Effect = sequence(&move_to(permanents(Filter::All(&[land(), ELSEWHERE]))));

pub static CARD: CardDef = Printed::EnchantmentAlteration
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Subtype(Subtype::Aura),
            Filter::AttachedTo(&permanents(Filter::AnyOf(&[creature(), land()]))),
        ])))
        .effect(&if_else(
            Condition::Is(HOST, creature()),
            &if_else(Condition::Is(HOST, land()), &TO_EITHER, &TO_CREATURE),
            &TO_LAND,
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ALTERATION: &str = Card::EnchantmentAlteration;
    const HOLY: &str = Card::HolyStrength;
    const GROWTH: &str = Card::WildGrowth;
    /// A creature with protection from white, which Holy Strength can't enchant.
    const KNIGHT: &str = Card::BlackKnight;

    pub const SCENARIOS: &[Scenario] = &[
        // The new host is another creature that the Aura can enchant, of either player.
        Scenario::new("Enchantment Alteration moves an Aura to another creature")
            .interaction(&[HOLY, KNIGHT])
            .battlefield(P0, &[Card::Plains, Card::Island])
            .battlefield(
                P1,
                &[Prop::Vanilla, Prop::GreenCreature, Prop::Flier, KNIGHT],
            )
            .hand(P0, &[HOLY, ALTERATION])
            .actions(&[
                ME.casts(HOLY),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.casts(ALTERATION),
                Resolve,
                ME.deciding(DecisionKind::ChooseObject, 2),
                ME.picks(Prop::GreenCreature),
                THEM.pt(Prop::GreenCreature, 3, 4),
                THEM.pt(Prop::Vanilla, 2, 1),
                ME.controls(HOLY, 1),
            ]),
        // An Aura on a land moves to another land, and a creature is not offered.
        Scenario::new("Enchantment Alteration moves an Aura to another land")
            .interaction(&[GROWTH])
            .battlefield(P0, &[Card::Forest, Card::Island])
            .battlefield(P1, &[Card::Mountain, Card::Swamp, Prop::Vanilla])
            .hand(P0, &[GROWTH, ALTERATION])
            .actions(&[
                ME.casts(GROWTH),
                ME.targets(Card::Forest),
                Resolve,
                ME.casts(ALTERATION),
                Resolve,
                ME.deciding(DecisionKind::ChooseObject, 3),
                ME.picks(Card::Mountain),
                ME.controls(GROWTH, 1),
            ]),
    ];
}
