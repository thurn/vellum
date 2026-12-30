// Generated from the card store by `just card header`: notes go below the end marker.
//! Three Dog, Galaxy News DJ {1}{R}{W}
//! Legendary Creature — Human Bard, 1/5
//!
//! Whenever you attack, you may pay {2} and sacrifice an Aura attached to Three Dog. When you
//! sacrifice an Aura this way, for each other attacking creature you control, create a token that's
//! a copy of that Aura attached to that creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The creatures that get a copy of the Aura: "each other attacking creature you control".
static OTHER_ATTACKERS: Objects = Objects::Other(&Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[Filter::Attacking, creature(), yours()]),
});

pub static CARD: CardDef = Printed::ThreeDogGalaxyNewsDj
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You)).effect(&sequence(&[
            may_pay_cost(
                you(),
                Cost::of(
                    mana("{2}"),
                    &[CostPart::sacrifice(Filter::All(&[
                        Filter::Subtype(Subtype::Aura),
                        Filter::AttachedTo(&this()),
                    ]))],
                ),
            ),
            reflexive_carrying_objects(
                Condition::Is(Objects::Sacrificed, Filter::Subtype(Subtype::Aura)),
                1,
                &Objects::Sacrificed,
            ),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&create_copies_arriving(
            you(),
            Objects::Carried,
            Amount::Fixed(1),
            None,
            &Arrival::attached_to(&OTHER_ATTACKERS),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DOG: &str = Card::ThreeDogGalaxyNewsDj;
    const STRENGTH: &str = Card::HolyStrength;
    const ROLLICKER: &str = Card::NyxbornRollicker;
    const PLAINS: &str = Card::Plains;
    const MOUNTAIN: &str = Card::Mountain;

    /// P0 casts Nyxborn Rollicker for its bestow cost.
    const BESTOW: Action = Action::Cast {
        player: P0,
        card: ROLLICKER,
        face: FaceIx::BESTOWED,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        // Shroud doesn't stop the copy, because the ability has no target. Protection from
        // enchantments does, so that token is never created.
        Scenario::new("Three Dog copies the Aura onto each other attacker it can enchant")
            .interaction(&[STRENGTH, Card::DeadlyInsect, Card::AzoriusFirstWing])
            .hand(P0, &[STRENGTH])
            .battlefield(
                P0,
                &[
                    DOG,
                    Prop::Vanilla,
                    Prop::Flier,
                    Card::DeadlyInsect,
                    Card::AzoriusFirstWing,
                    PLAINS,
                    PLAINS,
                    PLAINS,
                ],
            )
            .actions(&[
                ME.casts(STRENGTH),
                ME.targets(DOG),
                Resolve,
                ME.pt(DOG, 2, 7),
                ME.passes(),
                ME.attacks_with(DOG),
                ME.attacks_with(Prop::Vanilla),
                ME.attacks_with(Card::DeadlyInsect),
                ME.attacks_with(Card::AzoriusFirstWing),
                ME.done_attacking(),
                Resolve,
                ME.picks_up_to(STRENGTH),
                ME.has(Zone::Graveyard, STRENGTH, 1),
                ME.pt(DOG, 1, 5),
                Resolve,
                ME.controls(STRENGTH, 2),
                ME.pt(Prop::Vanilla, 3, 3),
                ME.pt(Card::DeadlyInsect, 7, 3),
                ME.pt(Card::AzoriusFirstWing, 2, 2),
            ]),
        // The Role is a token that has ceased to exist by the time the ability resolves.
        Scenario::new("Three Dog copies a sacrificed Aura token as it last existed")
            .interaction(&[Card::MonstrousRage])
            .hand(P0, &[Card::MonstrousRage])
            .battlefield(P0, &[DOG, Prop::Vanilla, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .actions(&[
                ME.casts(Card::MonstrousRage),
                ME.targets(DOG),
                Resolve,
                ME.controls("Monster", 1),
                ME.passes(),
                ME.attacks_with(DOG),
                ME.attacks_with(Prop::Vanilla),
                Resolve,
                ME.picks_up_to("Monster"),
                ME.controls("Monster", 0),
                Resolve,
                ME.controls("Monster", 1),
                ME.pt(Prop::Vanilla, 3, 2),
            ]),
        // Being bestowed is no copiable value (CR 702.103b), so each token is a creature.
        Scenario::new("Three Dog copies a bestowed Aura as an unattached creature")
            .interaction(&[ROLLICKER])
            .hand(P0, &[ROLLICKER])
            .battlefield(
                P0,
                &[DOG, Prop::Vanilla, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
            )
            .actions(&[
                BESTOW,
                ME.targets(DOG),
                Resolve,
                ME.passes(),
                ME.attacks_with(DOG),
                ME.attacks_with(Prop::Vanilla),
                Resolve,
                ME.picks_up_to(ROLLICKER),
                Resolve,
                ME.controls(ROLLICKER, 1),
                ME.token_pt(ROLLICKER, 1, 1),
                ME.pt(Prop::Vanilla, 2, 1),
            ]),
        Scenario::new("Three Dog attacking alone creates no copy")
            .interaction(&[ROLLICKER])
            .hand(P0, &[ROLLICKER])
            .battlefield(P0, &[DOG, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .actions(&[
                BESTOW,
                Resolve,
                ME.passes(),
                ME.attacks_with(DOG),
                Resolve,
                ME.picks_up_to(ROLLICKER),
                Resolve,
                ME.controls(ROLLICKER, 0),
                ME.has(Zone::Graveyard, ROLLICKER, 1),
            ]),
    ];
}
