// Generated from the card store by `just card header`: notes go below the end marker.
//! Call Damage Control {1}{G}
//! Sorcery
//!
//! Choose up to two. Return those cards from your graveyard to your hand.
//! • Target artifact card.
//! • Target creature card.
//! • Target enchantment card.
//! • Target land card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target [type] card" in your graveyard, which the spell returns with those of its other mode.
const fn returned(card: &'static [TargetSpec]) -> Mode {
    Mode::new(&const { return_to_hand(target()) }, card)
}

static RETURNS: Modal = Modal::choose(
    ModeCount::up_to(&Amount::Fixed(2), 4),
    &[
        returned(&[TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::ARTIFACT), yours()]),
        )]),
        returned(&[TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), yours()]),
        )]),
        returned(&[TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::ENCHANTMENT), yours()]),
        )]),
        returned(&[TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::LAND), yours()]),
        )]),
    ],
)
.together();

pub static CARD: CardDef = Printed::CallDamageControl
    .abilities(&[Ability::modal(&RETURNS)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CONTROL: &str = Card::CallDamageControl;
    const TEVAL: &str = Card::TevalTheBalancedScale;
    const LANDS: &[&str] = &[Card::Forest, Card::Forest, TEVAL];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The cards of both modes leave the graveyard together")
            .interaction(&[TEVAL])
            .battlefield(P0, LANDS)
            .hand(P0, &[CONTROL])
            .graveyard(P0, &[Prop::Artifact, Prop::GreenCreature])
            .actions(&[
                ME.casts(CONTROL),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                Resolve,
                ME.has(Zone::Hand, Prop::Artifact, 1),
                ME.has(Zone::Hand, Prop::GreenCreature, 1),
                stack(1),
                Resolve,
                ME.controls(Token::ZombieDruidToken.name, 1),
            ]),
        Scenario::new("The spell can be cast with no mode chosen")
            .battlefield(P0, &[Card::Forest, Card::Forest])
            .hand(P0, &[CONTROL])
            .graveyard(P0, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(CONTROL),
                ME.answers(DecisionKind::Mode, Pick::Pass),
                stack(1),
                Resolve,
                ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
                ME.has(Zone::Graveyard, CONTROL, 1),
            ]),
        // No card in the graveyard can be a target, so there is no mode to choose.
        Scenario::new("The spell can be cast with an empty graveyard")
            .battlefield(P0, &[Card::Forest, Card::Forest])
            .hand(P0, &[CONTROL])
            .actions(&[
                ME.casts(CONTROL),
                stack(1),
                Resolve,
                ME.has(Zone::Graveyard, CONTROL, 1),
            ]),
    ];
}
