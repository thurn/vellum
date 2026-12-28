// Generated from the card store by `just card header`: notes go below the end marker.
//! Steward of the Harvest {3}{G}
//! Creature — Human Druid, 3/3
//!
//! When this creature enters, exile up to three target land cards from your graveyard.
//! Creatures you control have all activated abilities of all land cards exiled with this creature.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LENT: Lent = Lent {
    from: LentFrom::ExiledWithThis(Filter::Types(Types::LAND)),
    which: Lends::Activated,
};

static LEND_ABILITIES: LayerSpec = LayerSpec {
    affected: permanents(creature_you_control()),
    condition: None,
    modifications: &[Modification::Lend(&LENT)],
};

pub static CARD: CardDef = Printed::StewardOfTheHarvest
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to(
                3,
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&exile_linked(target())),
        Ability::static_ability(&LEND_ABILITIES),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STEWARD: &str = Card::StewardOfTheHarvest;

    pub const SCENARIOS: &[Scenario] = &[
        // [CR 305.6]: "An object with the land card type and a basic land type has the intrinsic
        // ability “{T}: Add [mana symbol],” even if the text box doesn't actually contain that
        // text or the object has no text box." The Forest in exile lends that ability too.
        // [CR 305.6]: https://yawgatog.com/resources/magic-rules/#R3056
        Scenario::new("Another creature taps for the mana of an exiled Forest")
            .interaction(&[Card::LlanowarElves])
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .graveyard(P0, &[Card::Forest])
            .hand(P0, &[STEWARD, Card::LlanowarElves])
            .actions(&[
                ME.casts(STEWARD),
                Resolve,
                // The Forest is the one legal target, chosen unasked.
                ME.target_count(1),
                Resolve,
                ME.has(Zone::Exile, Card::Forest, 1),
                ME.casts(Card::LlanowarElves),
                ME.tapped(Prop::Vanilla, 1),
                Resolve,
                ME.controls(Card::LlanowarElves, 1),
            ]),
        // [CR 201.5]: "Text that refers to the object it's on by name means just that particular
        // object and not any other objects with the same name". "Sacrifice this land" is paid
        // with the creature that has the ability.
        // [CR 201.5]: https://yawgatog.com/resources/magic-rules/#R2015
        Scenario::new("A creature with Strip Mine's ability is sacrificed for it")
            .interaction(&[Card::StripMine])
            .permanents(
                P0,
                &[
                    Permanent::new(STEWARD).exiled_with(&[Card::StripMine]),
                    Permanent::new(Prop::Vanilla),
                ],
            )
            .battlefield(P1, &[Card::Island])
            .actions(&[
                ME.activates_lent(Prop::Vanilla, 0, 1),
                // The Island is the one legal target, chosen unasked.
                ME.controls(Prop::Vanilla, 0),
                Resolve,
                THEM.controls(Card::Island, 0),
                ME.controls(STEWARD, 1),
            ]),
        // Each exiled card lends its own abilities, so two Strip Mines lend four.
        Scenario::new("Two exiled Strip Mines each lend their abilities")
            .interaction(&[Card::StripMine])
            .permanents(
                P0,
                &[Permanent::new(STEWARD).exiled_with(&[Card::StripMine, Card::StripMine])],
            )
            .battlefield(P1, &[Card::Island])
            .actions(&[
                ME.activates_lent(STEWARD, 0, 3),
                // The Island is the one legal target, chosen unasked.
                ME.controls(STEWARD, 0),
                Resolve,
                THEM.controls(Card::Island, 0),
            ]),
        Scenario::new("A Steward that exiled nothing lends nothing")
            .interaction(&[Card::StripMine])
            .battlefield(P0, &[STEWARD, Prop::Vanilla])
            .graveyard(P0, &[Card::StripMine])
            .battlefield(P1, &[Card::Island])
            .hand(P0, &[Card::Island])
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
        // The static ability reads who controls each creature now, so a creature that changes
        // controllers gains the abilities.
        Scenario::new("A stolen creature has the abilities the Steward lends")
            .interaction(&[Card::ActOfTreason, Card::StripMine])
            .permanents(
                P0,
                &[
                    Permanent::new(STEWARD)
                        .tapped()
                        .exiled_with(&[Card::StripMine]),
                    Permanent::new(Card::Mountain),
                    Permanent::new(Card::Mountain),
                    Permanent::new(Card::Mountain),
                ],
            )
            .battlefield(P1, &[Prop::Vanilla, Card::Island])
            .hand(P0, &[Card::ActOfTreason])
            .actions(&[
                ME.casts(Card::ActOfTreason),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.activates_lent(Prop::Vanilla, 0, 1),
                ME.targets(Card::Island),
                Resolve,
                THEM.controls(Card::Island, 0),
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
        Scenario::new("A creature stolen from the Steward's controller loses the abilities")
            .interaction(&[Card::ActOfTreason, Card::StripMine])
            .permanents(
                P1,
                &[
                    Permanent::new(STEWARD).exiled_with(&[Card::StripMine]),
                    Permanent::new(Prop::Vanilla),
                ],
            )
            .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .hand(P0, &[Card::ActOfTreason, Card::Island])
            .actions(&[
                ME.casts(Card::ActOfTreason),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.deciding(DecisionKind::Priority, 2),
            ]),
        // [CR 113.7a]: "Once activated or triggered, an ability exists on the stack
        // independently of its source."
        // [CR 113.7a]: https://yawgatog.com/resources/magic-rules/#R1137a
        Scenario::new("Returning the Steward ends the loan but not an activated ability")
            .interaction(&[Card::StripMine, Card::Unsummon])
            .permanents(
                P0,
                &[
                    Permanent::new(STEWARD)
                        .tapped()
                        .exiled_with(&[Card::StripMine]),
                    Permanent::new(Prop::Vanilla),
                    Permanent::new(Prop::Flier),
                    Permanent::new(Card::Island),
                ],
            )
            .battlefield(P1, &[Card::Forest])
            .hand(P0, &[Card::Unsummon, Card::Island])
            .actions(&[
                ME.activates_lent(Prop::Vanilla, 0, 1),
                ME.targets(Card::Forest),
                ME.casts(Card::Unsummon),
                ME.targets(STEWARD),
                Resolve,
                ME.has(Zone::Hand, STEWARD, 1),
                ME.deciding(DecisionKind::Priority, 1),
                Resolve,
                THEM.controls(Card::Forest, 0),
                ME.deciding(DecisionKind::Priority, 2),
            ]),
        // [CR 400.7]: "An object that moves from one zone to another becomes a new object with
        // no memory of, or relation to, its previous existence."
        // [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
        Scenario::new("A returned Steward does not lend from its old exile")
            .interaction(&[Card::Flickerwisp, Card::StripMine])
            .permanents(
                P0,
                &[
                    Permanent::new(STEWARD).exiled_with(&[Card::StripMine]),
                    Permanent::new(Prop::Vanilla).tapped(),
                    Permanent::new(Card::Plains),
                    Permanent::new(Card::Plains),
                    Permanent::new(Card::Plains),
                ],
            )
            .hand(P0, &[Card::Flickerwisp])
            .actions(&[
                ME.casts(Card::Flickerwisp),
                Resolve,
                ME.targets(STEWARD),
                Resolve,
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(STEWARD, 1),
                ME.has(Zone::Exile, Card::StripMine, 1),
                ME.deciding(DecisionKind::Priority, 1),
            ]),
    ];
}
