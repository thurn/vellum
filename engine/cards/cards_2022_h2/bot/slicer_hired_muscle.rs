// Generated from the card store by `just card header`: notes go below the end marker.
//! Slicer, Hired Muscle {4}{R}
//! Legendary Artifact Creature — Robot, 3/4
//!
//! More Than Meets the Eye {2}{R} (You may cast this card converted for {2}{R}.)
//! Double strike, haste
//! At the beginning of each opponent's upkeep, you may have that player gain control of Slicer
//! until end of turn. If you do, untap Slicer, goad it, and it can't be sacrificed this turn. If
//! you don't, convert it.
//!
//! Slicer, High-Speed Antagonist
//! Legendary Artifact — Vehicle, 3/2
//!
//! Living metal (During your turn, this Vehicle is also a creature.)
//! First strike, haste
//! Whenever Slicer deals combat damage to a player, convert it at end of combat.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::KeywordEffect;

const MORE_THAN_MEETS_THE_EYE: &[CastingOption] =
    &[CastingOption::MoreThanMeetsTheEye(mana("{2}{R}"))];

/// "It can't be sacrificed this turn", of the Slicer the handoff acted on.
static CANT_SACRIFICE_IT: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeSacrificed(Objects::Those),
    when: When::Never,
};

/// "At end of combat", of the Slicer that dealt the damage.
const AT_END_OF_COMBAT: Trigger =
    Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next();

pub static CARD: CardDef = card_with_shape(
    Card::SlicerHiredMuscle,
    PrintedShape::SlicerHiredMuscle,
    &[
        Printed::SlicerHiredMuscle
            .casting(MORE_THAN_MEETS_THE_EYE)
            .keywords(Keywords::DOUBLE_STRIKE.union(Keywords::HASTE))
            .abilities(&[Ability::triggered(&Trigger::step(
                TurnStep::Upkeep,
                Players::EachOpponent,
            ))
            .effect(&sequence(&[
                may(
                    you(),
                    &modify(
                        this(),
                        &[Modification::ControlBy(&that_player())],
                        Duration::EndOfTurn,
                    ),
                ),
                if_else(
                    if_you_do(),
                    &sequence(&[
                        Effect::Untap(this()),
                        goad(this()),
                        change_rule(&CANT_SACRIFICE_IT, Duration::EndOfTurn),
                    ]),
                    &Effect::Keyword(&KeywordEffect::Convert(this())),
                ),
            ]))])
            .wordings(&[Wording::of(0)
                .joined(&[Join::Stop, Join::And, Join::And])
                .refers(&[(2, Reference::It), (3, Reference::It), (4, Reference::It)])]),
        Printed::SlicerHighSpeedAntagonist
            .casting(MORE_THAN_MEETS_THE_EYE)
            .keywords(Keywords::FIRST_STRIKE.union(Keywords::HASTE))
            .abilities(&[
                Ability::living_metal(),
                Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
                    .effect(&delay_with(2, this())),
                Ability::triggered(&AT_END_OF_COMBAT)
                    .effect(&Effect::Keyword(&KeywordEffect::Convert(Objects::Carried))),
            ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SLICER: &str = Card::SlicerHiredMuscle;
    const BOMBARDMENT: &str = Card::GoblinBombardment;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The opponent whose upkeep it is takes Slicer and can't sacrifice it")
            .interaction(&[BOMBARDMENT])
            .battlefield(P0, &[SLICER])
            .battlefield(P1, &[BOMBARDMENT])
            .actions(&[
                ME.done_attacking(),
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                THEM.controls(SLICER, 1),
                THEM.can_activate(BOMBARDMENT, false),
                THEM.attacks_with(SLICER),
                THEM.done_attacking(),
                advance_to(3, TurnStep::Upkeep),
                ME.controls(SLICER, 1),
            ]),
        Scenario::new("A declined Slicer converts, and converts back after combat damage")
            .battlefield(P0, &[SLICER])
            .actions(&[
                ME.done_attacking(),
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                ME.no(),
                ME.controls(SLICER, 1),
                ME.creature(SLICER, false),
                advance_to(3, TurnStep::PrecombatMain),
                ME.attacks_with(SLICER),
                ME.done_attacking(),
                advance_to(3, TurnStep::PostcombatMain),
                THEM.life(17),
                ME.pt(SLICER, 3, 4),
            ]),
    ];
}
