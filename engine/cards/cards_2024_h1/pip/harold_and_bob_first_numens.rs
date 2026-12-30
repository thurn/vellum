// Generated from the card store by `just card header`: notes go below the end marker.
//! Harold and Bob, First Numens {2}{G}
//! Legendary Creature — Treefolk Mutant, 3/3
//!
//! Reach, vigilance
//! When Harold and Bob dies, if it was a creature, return it to the battlefield. It's an Aura
//! enchantment with enchant Forest you control and "Enchanted Forest has '{T}: Add three mana of
//! any one color. You get two rad counters.'" Harold and Bob loses all other abilities.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// What it is once it has died and returned: an Aura on a Forest of the player whose creature
/// died, with none of the abilities it had as a creature.
static RETURNED: PutOnto = PutOnto {
    changed: &[
        Modification::SetTypes(Types::ENCHANTMENT),
        Modification::SetSubtype(Subtype::Aura),
        Modification::LoseAllAbilities,
        Modification::grant(0),
        Modification::grant(1),
    ],
    ..onto_battlefield_under(Objects::TriggeredOnIn(Zone::Graveyard), Players::You)
};

pub static CARD: CardDef = Printed::HaroldAndBobFirstNumens
    .keywords(Keywords::REACH.union(Keywords::VIGILANCE))
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .only_if(&Condition::Is(Objects::TriggeredOn, creature()))
        .effect(&put_onto_battlefield(&RETURNED))])
    .grants(&[
        Ability::spell().target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Subtype(Subtype::Forest), yours()]),
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(2)],
        }),
        Ability::mana_then(
            Cost::TAP,
            &sequence(&[
                add_mana(you(), ManaSet::any_color(3)),
                Effect::AddPlayerCounters {
                    player: you(),
                    kind: CounterKind::Rad,
                    count: Amount::Fixed(2),
                },
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HAROLD: &str = Card::HaroldAndBobFirstNumens;
    const BOLT: &str = Card::LightningBolt;

    const SETUP: Scenario = Scenario::setup().interaction(&[BOLT]).hand(P0, &[BOLT]);

    pub const SCENARIOS: &[Scenario] = &[
        SETUP
            .titled("Harold and Bob returns as an Aura on the Forest you control")
            .battlefield(P0, &[HAROLD, Card::Forest, Card::Mountain])
            .battlefield(P1, &[Card::Forest])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(HAROLD),
                Resolve,
                // The only Forest that player 0 controls.
                Resolve,
                ME.controls(HAROLD, 1),
                ME.creature(HAROLD, false),
                ME.has_subtype(HAROLD, Subtype::Aura, true),
                ME.has_subtype(HAROLD, Subtype::Treefolk, false),
            ]),
        SETUP
            .titled("The Forest that Harold and Bob enchants adds three mana for two rad counters")
            .interaction(&[BOLT, Card::Divination])
            .hand(P0, &[BOLT, Card::Divination])
            .library(P0, &[Card::Forest; 3])
            .battlefield(P0, &[HAROLD, Card::Forest, Card::Mountain])
            .battlefield(P1, &[Card::Forest])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(HAROLD),
                Resolve,
                // The only Forest that player 0 controls.
                Resolve,
                // The three mana of one color pay for all of {2}{U}.
                ME.casts(Card::Divination),
                ME.tapped(Card::Forest, 1),
                ME.player_counters(CounterKind::Rad, 2),
                THEM.player_counters(CounterKind::Rad, 0),
            ]),
        SETUP
            .titled("with no Forest of yours Harold and Bob stays in the graveyard")
            .battlefield(P0, &[HAROLD, Card::Mountain])
            .battlefield(P1, &[Card::Forest])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(HAROLD),
                Resolve,
                Resolve,
                ME.controls(HAROLD, 0),
                ME.has(Zone::Graveyard, HAROLD, 1),
            ]),
    ];
}
