// Generated from the card store by `just card header`: notes go below the end marker.
//! Balloon Stand
//! Artifact — Attraction
//!
//! Visit — Choose one.
//! • Create a 1/1 red Balloon creature token with flying.
//! • Sacrifice a Balloon. If you do, target creature gains flying until end of turn.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BALLOON: CardDef = Token::BalloonToken.keywords(Keywords::FLYING).card();

static MODES: Modal = Modal::choose_one(&[
    Mode::new(&create_tokens(you(), &BALLOON, 1), &[]),
    Mode::new(
        &sequence(&[
            sacrifice_chosen(you(), Filter::Subtype(Subtype::Balloon), 1),
            if_then(
                Condition::Did,
                &modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::FLYING)],
                    Duration::EndOfTurn,
                ),
            ),
        ]),
        &[TargetSpec::creature()],
    ),
]);

pub static CARD: CardDef = Printed::BalloonStand
    .abilities(&[Ability::triggered(&Trigger::VISITED).choosing(&MODES)])
    .card()
    .creating(&[&BALLOON]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STAND: &str = Card::BalloonStand;
    const BALLOON: &str = "Balloon Token";
    /// Every creature type, so a Balloon too.
    const CHANGELING: &str = Card::WoodlandChangeling;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Balloon Stand makes a Balloon")
            .battlefield(P0, &[STAND])
            .visits(P0, 6)
            .actions(&[Resolve, ME.controls(BALLOON, 1), ME.token_pt(BALLOON, 1, 1)]),
        Scenario::new("Balloon Stand sacrifices a Balloon to give flying")
            .interaction(&[CHANGELING])
            .battlefield(P0, &[STAND, Prop::Vanilla, CHANGELING])
            .battlefield(P1, &[Prop::GreenCreature])
            .visits(P0, 6)
            .actions(&[
                ME.chooses_form(1),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.has(Zone::Graveyard, CHANGELING, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(18),
                ME.controls(Prop::Vanilla, 1),
            ]),
        Scenario::new("Balloon Stand with no Balloon sacrifices nothing")
            .battlefield(P0, &[STAND, Prop::Vanilla, Prop::Flier])
            .visits(P0, 6)
            .actions(&[
                ME.chooses_form(1),
                ME.targets(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.controls(Prop::Flier, 1),
            ]),
    ];
}
