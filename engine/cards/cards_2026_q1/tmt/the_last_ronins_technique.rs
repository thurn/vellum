// Generated from the card store by `just card header`: notes go below the end marker.
//! The Last Ronin's Technique {3}{W}
//! Instant
//!
//! Sneak {1}{W} (You may cast this spell for {1}{W} if you also return an unblocked attacker you
//! control to hand during the declare blockers step.)
//! Create three 1/1 white Ninja Turtle Spirit creature tokens. If this spell's sneak cost was paid,
//! they enter tapped and attacking.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Last Ronin's Technique
static NINJA_TURTLE_SPIRIT: CardDef = Token::NinjaTurtleSpiritToken.card();

pub static CARD: CardDef = Printed::TheLastRoninsTechnique
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Paid(CastingKind::Sneak),
        &create_attacking_tokens(you(), &NINJA_TURTLE_SPIRIT, 3, each_opponent()),
        &create_tokens(you(), &NINJA_TURTLE_SPIRIT, 3),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{1}{W}"))])
    .card()
    .creating(&[&NINJA_TURTLE_SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TECHNIQUE: &str = Card::TheLastRoninsTechnique;
    const SPIRIT: &str = "Ninja Turtle Spirit Token";
    const WALKER: &str = Prop::Planeswalker;
    const SNEAK: Action = Action::Cast {
        player: P0,
        card: TECHNIQUE,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Sneaked tokens enter attacking the defender chosen for each")
            .battlefield(P0, &[Card::Plains, Card::Plains, Prop::Vanilla])
            .battlefield(P1, &[WALKER])
            .hand(P0, &[TECHNIQUE])
            .actions(&[
                ME.attacks_with(Prop::Vanilla),
                ME.chooses(DecisionKind::AttackTarget, WALKER),
                advance_to(1, TurnStep::DeclareBlockers),
                SNEAK,
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                Resolve,
                ME.chooses(DecisionKind::AttackTarget, WALKER),
                ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
                ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
                ME.tapped(SPIRIT, 3),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
                THEM.has_loyalty(WALKER, 2),
            ]),
        Scenario::new("Tokens cast for the mana cost arrive untapped and not attacking")
            .battlefield(P0, &[Card::Plains; 4])
            .hand(P0, &[TECHNIQUE])
            .actions(&[
                ME.casts(TECHNIQUE),
                Resolve,
                ME.controls(SPIRIT, 3),
                ME.tapped(SPIRIT, 0),
                ME.attacking(SPIRIT, 0),
            ]),
    ];
}
