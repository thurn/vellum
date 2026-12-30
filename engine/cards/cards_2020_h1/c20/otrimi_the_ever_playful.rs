// Generated from the card store by `just card header`: notes go below the end marker.
//! Otrimi, the Ever-Playful {3}{B}{G}{U}
//! Legendary Creature — Nightmare Beast, 6/6
//!
//! Mutate {1}{B}{G}{U} (If you cast this spell for its mutate cost, put it over or under target
//! non-Human creature you own. They mutate into the creature on top plus all abilities from under
//! it.)
//! Trample
//! Whenever this creature deals combat damage to a player, return target creature card with mutate
//! from your graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OtrimiTheEverPlayful
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[creature(), Filter::HasMutate, Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{1}{B}{G}{U}"), 0)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OTRIMI: &str = Card::OtrimiTheEverPlayful;
    const LEECHER: &str = Card::Mindleecher;
    const BEARS: &str = Card::GrizzlyBears;

    /// Casts `card` for its mutate cost, its first option.
    const fn mutates(card: &'static str) -> Action {
        Action::Cast {
            player: P0,
            card,
            face: FaceIx::FRONT,
            costs: Castings::only(0),
        }
    }

    /// Otrimi is a commander in the command zone, and Mindleecher is in hand to join its pile.
    const PILE: Scenario = Scenario::setup()
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[OTRIMI])
        .command_zone(P1, &[Prop::Flier])
        .battlefield(
            P0,
            &[
                BEARS,
                Prop::Flier,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Swamp,
                Card::Forest,
                Card::Island,
            ],
        )
        .hand(P0, &[LEECHER])
        .library(P0, &[Card::Forest; 3])
        .library(P1, &[Card::Mountain, Card::Island, Card::Island]);

    pub const SCENARIOS: &[Scenario] = &[
        // CR 731.3: "If a merged permanent leaves the battlefield, one permanent leaves the
        // battlefield and each of the individual components are put into the appropriate zone."
        PILE.titled("Otrimi mutates from the command zone, and only it returns from a dead pile")
            .interaction(&[LEECHER, Card::GetLost])
            .battlefield(P1, &[Card::Plains, Card::Plains])
            .hand(P1, &[Card::GetLost])
            .actions(&[
                mutates(OTRIMI),
                ME.targets(BEARS),
                Resolve,
                ME.yes(),
                ME.pt(OTRIMI, 6, 6),
                mutates(LEECHER),
                ME.targets(OTRIMI),
                Resolve,
                ME.yes(),
                Resolve,
                ME.pt(LEECHER, 5, 5),
                ME.controls(OTRIMI, 0),
                ME.passes(),
                THEM.casts(Card::GetLost),
                THEM.targets(LEECHER),
                ME.picks(BEARS),
                ME.picks(OTRIMI),
                ME.yes(),
                ME.has(Zone::Command, OTRIMI, 1),
                ME.has(Zone::Graveyard, LEECHER, 1),
                ME.has(Zone::Graveyard, BEARS, 1),
            ]),
        // The pile keeps Otrimi's name, power and toughness, and mutates with Mindleecher's
        // ability from under it.
        PILE.titled("Otrimi stays on top of a pile that Mindleecher goes under")
            .interaction(&[LEECHER])
            .actions(&[
                mutates(OTRIMI),
                ME.targets(BEARS),
                Resolve,
                ME.yes(),
                mutates(LEECHER),
                ME.targets(OTRIMI),
                Resolve,
                ME.no(),
                Resolve,
                ME.pt(OTRIMI, 6, 6),
                ME.controls(LEECHER, 0),
                THEM.has(Zone::Exile, Card::Mountain, 1),
                ME.plays(Card::Mountain),
                ME.controls(Card::Mountain, 1),
            ]),
    ];
}
