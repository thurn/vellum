// Generated from the card store by `just card header`: notes go below the end marker.
//! Pia's Revolution {2}{R}
//! Enchantment
//!
//! Whenever a nontoken artifact is put into your graveyard from the battlefield, return that card
//! to your hand unless target opponent has this enchantment deal 3 damage to them.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PiasRevolution
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::PutIntoGraveyard {
                    from: Some(Zone::Battlefield),
                },
                vellum_card::Subject::A(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Not(&Filter::Token),
                ])),
            )
            .whose(Players::You)
        },
    )
    .target(&TargetSpec::opponent())
    .effect(&sequence(&[
        may(target_player(), &deal_damage_to(target_player(), 3)),
        if_then(
            Condition::Not(&Condition::Did),
            &return_to_hand(that_card_from_your_graveyard()),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PIA: &str = Card::PiasRevolution;
    const SHATTER: &str = Card::Shatter;
    const COP: &str = Card::CircleOfProtectionRed;

    /// Three players, the first of whom has the enchantment and destroys their own artifact.
    const POD: Scenario = Scenario::new("pod")
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[Prop::Flier])
        .command_zone(P1, &[Prop::Flier])
        .command_zone(P2, &[Prop::Flier])
        .interaction(&[SHATTER])
        .battlefield(P0, &[PIA, Prop::Artifact, Card::Mountain, Card::Mountain])
        .hand(P0, &[SHATTER]);

    pub const SCENARIOS: &[Scenario] = &[
        // The opponent chose to have the damage dealt, so the artifact stays in the graveyard
        // though the Circle prevents all 3 damage ([CR 118.12]).
        //
        // [CR 118.12]: https://yawgatog.com/resources/magic-rules/#R11812
        Scenario::new("damage that is accepted and then prevented keeps the artifact away")
            .interaction(&[SHATTER, COP, Card::HillGiant])
            .battlefield(P0, &[PIA, Prop::Artifact, Card::Mountain, Card::Mountain])
            .hand(P0, &[SHATTER])
            .battlefield(P1, &[COP, Card::Plains, Card::HillGiant])
            .actions(&[
                ME.casts(SHATTER),
                Resolve,
                stack(1),
                ME.passes(),
                THEM.activates(COP, 0),
                THEM.picks(PIA),
                Resolve,
                THEM.yes(),
                THEM.life(20),
                ME.has(Zone::Graveyard, Prop::Artifact, 1),
                ME.has_cards(Zone::Hand, 0),
            ]),
        POD.titled("only the targeted opponent of two may take the damage")
            .actions(&[
                ME.casts(SHATTER),
                Resolve,
                ME.targets_player(Player(P2)),
                Resolve,
                Player(P2).yes(),
                Player(P1).life(40),
                Player(P2).life(37),
                ME.has(Zone::Graveyard, Prop::Artifact, 1),
            ]),
        POD.titled("the targeted opponent of two declines and the artifact returns")
            .actions(&[
                ME.casts(SHATTER),
                Resolve,
                ME.targets_player(Player(P2)),
                Resolve,
                Player(P2).no(),
                Player(P1).life(40),
                Player(P2).life(40),
                ME.has(Zone::Hand, Prop::Artifact, 1),
            ]),
        // The card has no owner in the shared graveyard, and returns to the hand of the
        // enchantment's controller all the same.
        Scenario::new("your artifact returns to your hand from a shared graveyard")
            .interaction(&[SHATTER])
            .battlefield(P0, &[PIA, Prop::Artifact, Card::Mountain, Card::Mountain])
            .hand(P0, &[SHATTER])
            .shared_library(&[Card::Island, Card::Island])
            .actions(&[
                ME.casts(SHATTER),
                Resolve,
                Resolve,
                THEM.no(),
                ME.has(Zone::Hand, Prop::Artifact, 1),
                THEM.life(20),
            ]),
    ];
}
