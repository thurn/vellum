// Generated from the card store by `just card header`: notes go below the end marker.
//! Starscream, Power Hungry {3}{B}
//! Legendary Artifact Creature — Robot, 2/3
//!
//! More Than Meets the Eye {2}{B} (You may cast this card converted for {2}{B}.)
//! Flying
//! Whenever you draw a card, if you're the monarch, target opponent loses 2 life.
//! Whenever one or more creatures deal combat damage to you, convert Starscream.
//!
//! Starscream, Seeker Leader
//! Legendary Artifact — Vehicle, 2/3
//!
//! Living metal (During your turn, this Vehicle is also a creature.)
//! Flying, menace, haste
//! Whenever Starscream deals combat damage to a player, if there is no monarch, that player becomes
//! the monarch.
//! Whenever you become the monarch, convert Starscream.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{KeywordEffect, PlayerDesignation};

/// "Convert Starscream."
const CONVERT: Effect = Effect::Keyword(&KeywordEffect::Convert(this()));
const MORE_THAN_MEETS_THE_EYE: &[CastingOption] =
    &[CastingOption::MoreThanMeetsTheEye(mana("{2}{B}"))];
/// "If you're the monarch."
static YOU_ARE_MONARCH: Condition = Condition::Holds(Players::You, PlayerDesignation::Monarch);

pub static CARD: CardDef = card_with_shape(
    Card::StarscreamPowerHungry,
    PrintedShape::StarscreamPowerHungry,
    &[
        Printed::StarscreamPowerHungry
            .casting(MORE_THAN_MEETS_THE_EYE)
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::triggered(&Trigger::draws(Players::You))
                    .only_if(&YOU_ARE_MONARCH)
                    .target(&TargetSpec::opponent())
                    .effect(&Effect::LoseLife {
                        player: target_player(),
                        amount: Amount::Fixed(2),
                    }),
                Ability::triggered(&Trigger::combat_damage_batch(creature(), Players::You))
                    .effect(&CONVERT),
            ]),
        Printed::StarscreamSeekerLeader
            .casting(MORE_THAN_MEETS_THE_EYE)
            .keywords(
                Keywords::FLYING
                    .union(Keywords::MENACE)
                    .union(Keywords::HASTE),
            )
            .abilities(&[
                Ability::living_metal(),
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
                    .only_if(&Condition::NoMonarch)
                    .effect(&become_monarch(that_player())),
                Ability::triggered(&Trigger::takes(PlayerDesignation::Monarch, Players::You))
                    .effect(&CONVERT),
            ]),
    ],
)
.creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HUNGRY: &str = Card::StarscreamPowerHungry;
    const LEADER: &str = "Starscream, Seeker Leader";
    const THORN: &str = Card::ThornOfTheBlackRose;
    const ENTOURAGE: &str = Card::EntourageOfTrest;
    const SHIFT: &str = Card::Cloudshift;
    const DRAWN: &str = Card::ReachThroughMists;

    const FRONT: Permanent = Permanent::new(HUNGRY);
    const BACK: Permanent = Permanent::new(HUNGRY).transformed();
    const TAPPED: Permanent = Permanent {
        tapped: true,
        ..FRONT
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Starscream makes an opponent lose 2 life as the monarch draws")
            .interaction(&[THORN])
            .permanents(P0, &[FRONT])
            .hand(P0, &[THORN])
            .battlefield(P0, &[Card::Swamp; 4])
            .library(P0, &[Card::Plains; 3])
            .actions(&[
                ME.casts(THORN),
                Resolve,
                Resolve,
                ME.designation(PlayerDesignation::Monarch, true),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                THEM.life(18),
            ]),
        Scenario::new("Starscream ignores a draw while nobody is the monarch")
            .interaction(&[DRAWN])
            .permanents(P0, &[FRONT])
            .hand(P0, &[DRAWN])
            .battlefield(P0, &[Card::Island])
            .library(P0, &[Card::Plains; 3])
            .actions(&[ME.casts(DRAWN), Resolve, stack(0), THEM.life(20)]),
        Scenario::new("two creatures damaging Starscream's controller convert it once")
            .at(2, P1, TurnStep::PrecombatMain)
            .permanents(P0, &[TAPPED])
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                THEM.attacks_with(Prop::Flier),
                advance_to(2, TurnStep::CombatDamage),
                stack(1),
                Resolve,
                ME.controls(LEADER, 1),
            ]),
        // The damaged player takes the crown only while nobody has it. When Starscream's
        // controller then takes it from them by combat damage, Starscream converts back.
        Scenario::new(
            "Starscream crowns the player it damages and converts when it takes the crown",
        )
        .permanents(P0, &[BACK])
        .battlefield(P0, &[Prop::Vanilla])
        .library(P0, &[Card::Plains; 4])
        .library(P1, &[Card::Plains; 4])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(LEADER),
            ME.attacks_with(Prop::Vanilla),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            THEM.designation(PlayerDesignation::Monarch, true),
            ME.controls(LEADER, 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(LEADER),
            ME.done_attacking(),
            advance_to(3, TurnStep::CombatDamage),
            Resolve,
            ME.designation(PlayerDesignation::Monarch, true),
            Resolve,
            ME.controls(HUNGRY, 1),
        ]),
        // The crown is taken before Starscream's ability resolves, so its "if" is false.
        Scenario::new("Starscream's crown is not given once somebody is the monarch")
            .interaction(&[ENTOURAGE, SHIFT])
            .permanents(P0, &[BACK])
            .battlefield(P0, &[ENTOURAGE, Card::Plains])
            .hand(P0, &[SHIFT])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(LEADER),
                ME.done_attacking(),
                advance_to(1, TurnStep::CombatDamage),
                ME.casts(SHIFT),
                ME.targets(ENTOURAGE),
                Resolve,
                Resolve,
                ME.designation(PlayerDesignation::Monarch, true),
                Resolve,
                ME.controls(HUNGRY, 1),
                Resolve,
                THEM.designation(PlayerDesignation::Monarch, false),
                ME.designation(PlayerDesignation::Monarch, true),
            ]),
        Scenario::new("Starscream cast converted can attack at once")
            .hand(P0, &[HUNGRY])
            .battlefield(P0, &[Card::Swamp; 3])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: HUNGRY,
                    face: FaceIx::BACK,
                    costs: Castings::only(0),
                },
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(LEADER),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                THEM.life(18),
                THEM.designation(PlayerDesignation::Monarch, true),
            ]),
    ];
}
