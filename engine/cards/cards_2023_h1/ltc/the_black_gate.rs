// Generated from the card store by `just card header`: notes go below the end marker.
//! The Black Gate
//! Legendary Land — Gate
//!
//! As The Black Gate enters, you may pay 3 life. If you don't, it enters tapped.
//! {T}: Add {B}.
//! {1}{B}, {T}: Choose a player with the most life or tied for most life. Target creature can't be
//! blocked by creatures that player controls this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheBlackGate
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_pay_life(3)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                choose_player_among(you(), &Filter::Whose(&Players::MostLife)),
                change_rule(
                    &blocked_by(
                        target(),
                        BlockedBy::Matching(&Filter::Whose(&Players::Chosen)),
                    ),
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "creatures of the player chosen among those tied for most life can't block it",
        )
        .battlefield(
            P0,
            &[Card::TheBlackGate, Card::Swamp, Card::Swamp, Prop::Vanilla],
        )
        .battlefield(P1, &[Prop::GreenCreature])
        .actions(&[
            ME.activates(Card::TheBlackGate, 2),
            ME.targets(Prop::Vanilla),
            Resolve,
            ME.chooses_player(THEM),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(Prop::Vanilla),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
        Scenario::new("creatures of a player with less life can still block it")
            .battlefield(
                P0,
                &[Card::TheBlackGate, Card::Swamp, Card::Swamp, Prop::Vanilla],
            )
            .battlefield(P1, &[Prop::GreenCreature])
            .life(P1, 10)
            .actions(&[
                ME.activates(Card::TheBlackGate, 2),
                ME.targets(Prop::Vanilla),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenCreature),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(10),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
    ];
}
