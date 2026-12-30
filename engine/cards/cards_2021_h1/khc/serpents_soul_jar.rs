// Generated from the card store by `just card header`: notes go below the end marker.
//! Serpent's Soul-Jar {2}{B}
//! Artifact
//!
//! Whenever an Elf you control dies, exile it.
//! {T}, Pay 2 life: Until end of turn, you may cast a creature spell from among cards exiled with
//! this artifact.
// End of the generated card header.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Elf),
        Filter::Whose(&Players::You),
    ])),
);

/// "You may cast a creature spell from among cards exiled with this artifact."
static CAST_EXILED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CastOneExiledWithThis(creature()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::SerpentsSoulJar
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .effect(&exile_linked(Objects::TriggeredOnIn(Zone::Graveyard))),
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::Life(2)])).effect(
            &Effect::ChangeRule {
                rule: &CAST_EXILED,
                duration: Duration::EndOfTurn,
            },
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JAR: &str = Card::SerpentsSoulJar;
    const KEY: &str = Card::VoltaicKey;
    const ELVES: &str = Card::LlanowarElves;
    const BOLT: &str = Card::LightningBolt;
    const OPALESCENCE: &str = Card::Opalescence;
    const PROWESS: &str = Card::ProwessOfTheFair;

    pub const SCENARIOS: &[Scenario] = &[
        // The second activation's permission is its own, so a turn with two casts two.
        Scenario::new("Each activation of the Jar lets one more creature spell be cast")
            .interaction(&[ELVES, BOLT, KEY])
            .battlefield(
                P0,
                &[
                    JAR,
                    KEY,
                    ELVES,
                    ELVES,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[BOLT, BOLT])
            .library(P0, &[Card::Swamp; 8])
            .library(P1, &[Card::Swamp; 8])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(ELVES),
                Resolve,
                Resolve,
                ME.casts(BOLT),
                ME.targets(ELVES),
                Resolve,
                Resolve,
                ME.has(Zone::Exile, ELVES, 2),
                ME.activates(JAR, 1),
                Resolve,
                ME.life(18),
                ME.casts(ELVES),
                Resolve,
                ME.controls(ELVES, 1),
                ME.activates(KEY, 0),
                ME.targets(JAR),
                Resolve,
                ME.activates(JAR, 1),
                Resolve,
                ME.life(16),
                ME.casts(ELVES),
                Resolve,
                ME.controls(ELVES, 2),
            ]),
        Scenario::new("An Elf that dies after the Jar's ability resolves may be cast")
            .interaction(&[ELVES, BOLT])
            .battlefield(P0, &[JAR, ELVES, Card::Mountain, Card::Forest])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.activates(JAR, 1),
                Resolve,
                ME.casts(BOLT),
                ME.targets(ELVES),
                Resolve,
                Resolve,
                ME.has(Zone::Exile, ELVES, 1),
                ME.casts(ELVES),
                Resolve,
                ME.controls(ELVES, 1),
                ME.life(18),
            ]),
        // The exiled Kindred Enchantment is an Elf card but no creature spell, so only the card in
        // hand can be cast.
        Scenario::new("The Jar casts no spell that is not a creature spell")
            .interaction(&[OPALESCENCE, PROWESS, BOLT])
            .battlefield(
                P0,
                &[
                    JAR,
                    OPALESCENCE,
                    PROWESS,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Plains,
                ],
            )
            .hand(P0, &[BOLT, Prop::Artifact])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(PROWESS),
                Resolve,
                Resolve,
                ME.has(Zone::Exile, PROWESS, 1),
                ME.activates(JAR, 1),
                Resolve,
                ME.deciding(DecisionKind::Priority, 2),
            ]),
    ];
}
