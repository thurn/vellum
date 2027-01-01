// Generated from the card store by `just card header`: notes go below the end marker.
//! Mavinda, Students' Advocate {2}{W}
//! Legendary Creature — Bird Advisor, 2/3
//!
//! Flying
//! {0}: You may cast target instant or sorcery card from your graveyard this turn. If that spell
//! doesn't target a creature you control, it costs {8} more to cast this way. If that spell would
//! be put into your graveyard, exile it instead. Activate only once each turn. (You still pay the
//! spell's costs. Timing rules for the spell still apply.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TARGETS_YOUR_CREATURE: RuleChange = RuleChange::spell_costs(
    Players::You,
    Filter::Targets {
        what: &Recipients::Permanents(permanents(creature_you_control())),
        only: false,
    },
    SpellCost::Less(8),
);

pub static CARD: CardDef = Printed::MavindaStudentsAdvocate
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(ManaCost::generic(0)))
        .once_each_turn()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            instant_or_sorcery(),
            yours(),
        ])))
        .effect(&permit_cast(
            you(),
            target(),
            Duration::EndOfTurn,
            CastTerms::PLAIN
                .costing_more_unless(8, &TARGETS_YOUR_CREATURE)
                .exiled_instead(),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MAVINDA: &str = Card::MavindaStudentsAdvocate;
    const GROWTH: &str = Card::GiantGrowth;
    const RAT_OUT: &str = Card::RatOut;

    pub const SCENARIOS: &[Scenario] = &[
        // One Forest pays for the Growth only with a creature of the caster's as its target.
        Scenario::new("Mavinda casts a spell at your creature for its own cost, then exiles it")
            .interaction(&[GROWTH])
            .battlefield(P0, &[MAVINDA, Prop::Vanilla, Card::Forest])
            .graveyard(P0, &[GROWTH])
            .battlefield(P1, &[Prop::Flier])
            .actions(&[
                ME.activates(MAVINDA, 0),
                Resolve,
                ME.casts(GROWTH),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(MAVINDA),
                Resolve,
                ME.pt(MAVINDA, 5, 6),
                ME.has(Zone::Exile, GROWTH, 1),
                ME.has(Zone::Graveyard, GROWTH, 0),
                ME.can_activate(MAVINDA, false),
            ]),
        // Rat Out may have no target, which would cost {8} more, so one Swamp pays for it only with
        // a creature of the caster's as its target: Mavinda or the other one.
        Scenario::new("Mavinda's spell with an optional target must target your creature")
            .interaction(&[RAT_OUT])
            .battlefield(P0, &[MAVINDA, Prop::Vanilla, Card::Swamp])
            .graveyard(P0, &[RAT_OUT])
            .battlefield(P1, &[Prop::Flier])
            .actions(&[
                ME.activates(MAVINDA, 0),
                Resolve,
                ME.casts(RAT_OUT),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(MAVINDA),
                ME.tapped(Card::Swamp, 1),
                Resolve,
                ME.pt(MAVINDA, 1, 2),
                ME.has(Zone::Exile, RAT_OUT, 1),
            ]),
        Scenario::new("Mavinda's spell at an opponent's creature costs eight more")
            .interaction(&[GROWTH])
            .battlefield(
                P0,
                &[
                    MAVINDA,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .graveyard(P0, &[GROWTH])
            .battlefield(P1, &[Prop::Flier])
            .actions(&[
                ME.activates(MAVINDA, 0),
                Resolve,
                ME.casts(GROWTH),
                ME.targets(Prop::Flier),
                ME.tapped(Card::Forest, 9),
                Resolve,
                ME.has(Zone::Exile, GROWTH, 1),
            ]),
        // Divination has no target, so with three Islands it can't be cast at all.
        Scenario::new("Mavinda's spell with no target costs eight more")
            .interaction(&[Card::Divination])
            .battlefield(P0, &[MAVINDA, Card::Island, Card::Island, Card::Island])
            .graveyard(P0, &[Card::Divination])
            .hand(P0, &[Card::Plains])
            .actions(&[
                ME.activates(MAVINDA, 0),
                Resolve,
                // Pass, or play the Plains.
                ME.deciding(DecisionKind::Priority, 2),
            ]),
    ];
}
