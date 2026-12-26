// Generated from the card store by `just card header`: notes go below the end marker.
//! Bronzehide Lion {G}{W}
//! Creature — Cat, 3/3
//!
//! {G}{W}: This creature gains indestructible until end of turn.
//! When this creature dies, return it to the battlefield. It's an Aura enchantment with enchant
//! creature you control and "{G}{W}: Enchanted creature gains indestructible until end of turn,"
//! and it loses all other abilities.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// What it is once it has died and returned: an Aura that enchants a creature of the player whose
/// Lion died, with none of the abilities it had as a creature.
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

pub static CARD: CardDef = Printed::BronzehideLion
    .abilities(&[
        Ability::activated(Cost::mana(mana("{G}{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DIES).effect(&put_onto_battlefield(&RETURNED)),
    ])
    .grants(&[
        Ability::spell().target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[creature(), yours()]),
        )),
        Ability::activated(Cost::mana(mana("{G}{W}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LION: &str = Card::BronzehideLion;
    const BOLT: &str = Card::LightningBolt;

    /// Two Bolts, and the lands to cast both and to activate the Lion's ability once.
    const SETUP: Scenario = Scenario::setup()
        .interaction(&[BOLT])
        .hand(P0, &[BOLT, BOLT])
        .battlefield(
            P0,
            &[
                LION,
                Prop::Vanilla,
                Prop::Flier,
                Card::Mountain,
                Card::Mountain,
                Card::Forest,
                Card::Plains,
            ],
        )
        .battlefield(P1, &[Prop::GreenCreature]);

    pub const SCENARIOS: &[Scenario] = &[
        SETUP
            .titled("it returns as an Aura on a creature you control and protects that creature")
            .actions(&[
                ME.casts(BOLT),
                ME.targets(LION),
                Resolve,
                Resolve,
                // Your two creatures, and not the opponent's.
                ME.deciding(DecisionKind::ChooseObject, 2),
                ME.picks(Prop::Vanilla),
                ME.controls(LION, 1),
                ME.creature(LION, false),
                ME.has_subtype(LION, Subtype::Aura, true),
                ME.has_subtype(LION, Subtype::Cat, false),
                ME.activates_granted(LION, 1),
                Resolve,
                ME.casts(BOLT),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.controls(LION, 1),
            ]),
        SETUP
            .titled("the Aura goes to the graveyard for good when its creature dies")
            .actions(&[
                ME.casts(BOLT),
                ME.targets(LION),
                Resolve,
                Resolve,
                ME.picks(Prop::Vanilla),
                ME.casts(BOLT),
                ME.targets(Prop::Vanilla),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, LION, 1),
            ]),
        // Clone copies the opponent's Lion, which they then sacrifice, so it is the only one left.
        // It returns under its own name with none of its own abilities, so it copies nothing.
        SETUP
            .titled("a Clone that died as a copy of it returns as an Aura too")
            .interaction(&[BOLT, Card::Clone, Card::DiabolicEdict])
            .hand(P0, &[BOLT, Card::Clone, Card::DiabolicEdict])
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    Prop::Flier,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[LION])
            .actions(&[
                ME.casts(Card::Clone),
                Resolve,
                ME.picks_up_to(LION),
                ME.controls(LION, 1),
                ME.casts(Card::DiabolicEdict),
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                // The opponent has no creature for theirs to enchant.
                THEM.has(Zone::Graveyard, LION, 1),
                ME.casts(BOLT),
                ME.targets(LION),
                Resolve,
                Resolve,
                ME.deciding(DecisionKind::ChooseObject, 2),
                ME.picks(Prop::Vanilla),
                ME.controls(Card::Clone, 1),
                ME.creature(Card::Clone, false),
                ME.has_subtype(Card::Clone, Subtype::Aura, true),
            ]),
        SETUP
            .titled("with no creature of yours to enchant it stays in the graveyard")
            .hand(P0, &[BOLT])
            .battlefield(P0, &[LION, Card::Mountain])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(LION),
                Resolve,
                Resolve,
                ME.controls(LION, 0),
                ME.has(Zone::Graveyard, LION, 1),
            ]),
    ];
}
