// Generated from the card store by `just card header`: notes go below the end marker.
//! Victory Chimes {3}
//! Artifact
//!
//! Untap this artifact during each other player's untap step.
//! {T}: A player of your choice adds {C}.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static UNTAPS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::UntapDuringUntapStepOf {
        objects: Objects::This,
        players: Players::EachOpponent,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::VictoryChimes
    .abilities(&[
        Ability::rule_change(&UNTAPS),
        Ability::mana_for_chosen_player(
            Cost::of_parts(&[CostPart::TAP]),
            ManaSet::one(ManaColor::Colorless),
            &sequence(&[
                choose_value(you(), ChosenKind::Player),
                Effect::Mana(ManaGain::OfKind {
                    player: Players::Chosen,
                    kind: ManaColor::Colorless,
                    amount: Amount::Fixed(1),
                    spent_only: None,
                }),
            ]),
        ),
    ])
    .wordings(&[Wording::of(1).says_player_of_your_choice()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHIMES: &str = Card::VictoryChimes;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the chosen opponent gets the mana, and it untaps in their untap step")
            .battlefield(P0, &[CHIMES])
            .actions(&[
                ME.activates(CHIMES, 1),
                ME.chooses_player(THEM),
                THEM.mana(ManaColor::Colorless, 1),
                ME.mana(ManaColor::Colorless, 0),
                ME.tapped(CHIMES, 1),
                advance_to(2, TurnStep::Upkeep),
                ME.tapped(CHIMES, 0),
            ]),
        Scenario::new("its controller activates it to pay for a spell")
            .battlefield(P0, &[CHIMES, Card::Forest])
            .hand(P0, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(Prop::GreenCreature),
                ME.tapped(CHIMES, 1),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
            ]),
    ];
}
