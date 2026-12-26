// Generated from the card store by `just card header`: notes go below the end marker.
//! Orvar, the All-Form {3}{U}
//! Legendary Creature — Shapeshifter, 3/3
//!
//! Changeling
//! Whenever you cast an instant or sorcery spell, if it targets one or more other permanents you
//! control, create a token that's a copy of one of those permanents.
//! When a spell or ability an opponent controls causes you to discard this card, create a token
//! that's a copy of target permanent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "One or more other permanents you control", which the spell targets.
const OTHERS_YOU_CONTROL: Objects = Objects::Other(&Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::Whose(&Players::You),
});

/// "Whenever you cast an instant or sorcery spell, if it targets one or more other permanents you
/// control". The ability names the spell's targets again as it resolves, so it does nothing if none
/// of them is such a permanent then.
const AIMED_AT_YOURS: Trigger = Trigger::casts(
    Players::You,
    Filter::All(&[
        Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        Filter::Targets {
            what: &Recipients::Permanents(OTHERS_YOU_CONTROL),
            only: false,
        },
    ]),
);

pub static CARD: CardDef = Printed::OrvarTheAllForm
    .keywords(Keywords::CHANGELING)
    .abilities(&[
        Ability::triggered(&AIMED_AT_YOURS).effect(&sequence(&[
            choose(
                you(),
                Objects::Other(&Objects::CarriedYouControl),
                Prompt::new(Purpose::Choose).most(1),
            ),
            create_copy(you(), those()),
        ])),
        Ability::triggered(&Trigger::DISCARDED_BY_OPPONENT)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&create_copy(you(), target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ORVAR: &str = Card::OrvarTheAllForm;
    const GROWTH: &str = Card::GiantGrowth;

    /// Giant Growth on the Elk, with the Spirit as another creature of the same player that the
    /// opponent's Redirect can aim it at.
    const REDIRECTED: Scenario = Scenario::setup()
        .interaction(&[GROWTH, Card::Redirect])
        .battlefield(P0, &[ORVAR, Prop::Vanilla, Prop::Flier, Card::Forest])
        .hand(P0, &[GROWTH])
        .battlefield(P1, &[Card::Island; 4])
        .hand(P1, &[Card::Redirect, Card::Counterspell]);

    pub const SCENARIOS: &[Scenario] = &[
        // The ruling: the spell and its targets are checked again as the ability resolves.
        REDIRECTED
            .titled("the token copies what the spell targets as the ability resolves")
            .actions(&[
                ME.casts(GROWTH),
                ME.targets(Prop::Vanilla),
                stack(2),
                THEM.casts(Card::Redirect),
                Resolve,
                THEM.targets(Prop::Flier),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.controls(Prop::Flier, 2),
            ]),
        // The ruling: "If the spell itself has left the stack by that point, use the targets it had
        // when it left the stack".
        REDIRECTED
            .titled("a countered spell's last targets are the ones that count")
            .actions(&[
                ME.casts(GROWTH),
                ME.targets(Prop::Vanilla),
                THEM.casts(Card::Redirect),
                Resolve,
                THEM.targets(Prop::Flier),
                THEM.casts(Card::Counterspell),
                Resolve,
                // It was countered, so it gave the Spirit nothing.
                ME.pt(Prop::Flier, 3, 1),
                ME.controls(Prop::Vanilla, 1),
                ME.controls(Prop::Flier, 2),
            ]),
    ];
}
