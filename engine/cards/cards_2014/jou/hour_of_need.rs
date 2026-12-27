// Generated from the card store by `just card header`: notes go below the end marker.
//! Hour of Need {2}{U}
//! Instant
//!
//! Strive — This spell costs {1}{U} more to cast for each target beyond the first.
//! Exile any number of target creatures. For each creature exiled this way, its controller creates
//! a 4/4 blue Sphinx creature token with flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPHINX: CardDef = Token::SphinxToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::HourOfNeed
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::PerExtraTarget(&mana("{1}{U}")),
        ))
        .on_the_stack()
        .strive(),
        Ability::spell()
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::Permanent,
                creature(),
            ))
            .effect(&sequence(&[
                exile(target()),
                // The exiled cards, since an exiled creature is no longer the target it was.
                for_each_object(
                    those(),
                    &create_tokens(controller_of(Objects::Each), &SPHINX, 1),
                ),
            ])),
    ])
    .card()
    .creating(&[&SPHINX]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Each exiled creature's controller gets a Sphinx, and strive is paid for the second",
    )
    .hand(P0, &[Card::HourOfNeed])
    .battlefield(
        P0,
        &[
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Card::Island,
            Prop::GreenCreature,
        ],
    )
    .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
    .actions(&[
        ME.casts(Card::HourOfNeed),
        ME.target_count(2),
        ME.targets(Prop::GreenCreature),
        ME.targets(Prop::Vanilla),
        ME.tapped(Card::Island, 5),
        Resolve,
        ME.controls(Prop::GreenCreature, 0),
        THEM.controls(Prop::Vanilla, 0),
        THEM.controls(Prop::Flier, 1),
        ME.controls("Sphinx Token", 1),
        THEM.controls("Sphinx Token", 1),
        THEM.token_pt("Sphinx Token", 4, 4),
    ])];
}
