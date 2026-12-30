// Generated from the card store by `just card header`: notes go below the end marker.
//! Winter's Chill {X}{U}
//! Instant
//!
//! Cast this spell only during combat before blockers are declared.
//! X can't be greater than the number of snow lands you control.
//! Choose X target attacking creatures. For each of those creatures, its controller may pay {1} or
//! {2}. If that player doesn't, destroy that creature at end of combat. If that player pays only
//! {1}, prevent all combat damage that would be dealt to and dealt by that creature this combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SNOW_LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Supertypes(Supertypes::SNOW),
    Filter::Types(Types::LAND),
    yours(),
])));

/// One creature's controller has paid {2}, which nothing follows, or {1}, or nothing.
static FOR_EACH: Effect = sequence(&[
    may_pay_up_to(Players::ControllerOf(target()), mana("{1}"), 2),
    if_else(
        Condition::Compare(Amount::ThatMany, Comparison::Equal, Amount::Fixed(0)),
        &delay_with(2, target()),
        &if_then(
            Condition::Compare(Amount::ThatMany, Comparison::Equal, Amount::Fixed(1)),
            &prevent_damage(
                Recipients::Permanents(target()),
                Prevention::AllThisCombat,
                None,
                PreventSide::ToAndBy,
                true,
            ),
        ),
    ),
]);

pub static CARD: CardDef = Printed::WintersChill
    .cast_only_if(&Condition::During {
        turn: None,
        point: TurnPoint::InPhaseBefore(TurnStep::DeclareBlockers),
    })
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_x_at_most(&SNOW_LANDS)).on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::exactly_x(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Attacking]),
            ))
            .effect(&for_each_target(0, &FOR_EACH)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&destroy(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHILL: &str = Card::WintersChill;
    const SNOW: &str = Card::SnowCoveredIsland;

    /// Player 1 attacks with two creatures into player 0's three snow lands and Winter's Chill
    /// for two.
    const fn chilled(name: &'static str, theirs: &'static [&'static str]) -> Scenario {
        Scenario::new(name)
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[SNOW, SNOW, SNOW])
            .battlefield(P1, theirs)
            .hand(P0, &[CHILL])
    }

    /// A creature, three snow lands, and the mana for two sorceries that each give a combat.
    const MANY: [&str; 12] = {
        let mut all = [Card::Mountain; 12];
        all[0] = Prop::Vanilla;
        all[1] = SNOW;
        all[2] = SNOW;
        all[3] = SNOW;
        all
    };

    pub const SCENARIOS: &[Scenario] = &[
        // One creature for nothing and one for {1}: the first deals its damage and is destroyed at
        // end of combat, and the second deals none.
        chilled(
            "Winter's Chill destroys an unpaid creature and stops the damage of one paid {1}",
            &[Prop::GreenCreature, Prop::GreenWhiteCreature, Card::Forest],
        )
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(Prop::GreenCreature),
            THEM.attacks_with(Prop::GreenWhiteCreature),
            ME.casts(CHILL),
            ME.x(2),
            ME.targets(Prop::GreenCreature),
            // Both are one player's, so the caster says which is dealt with first (CR 608.2f).
            ME.chooses(DecisionKind::ChooseObject, Prop::GreenCreature),
            THEM.chooses_number(0),
            THEM.chooses_number(1),
            advance_to(2, TurnStep::CombatDamage),
            ME.life(18),
            advance_to(2, TurnStep::PostcombatMain),
            THEM.controls(Prop::GreenCreature, 0),
            THEM.controls(Prop::GreenWhiteCreature, 1),
        ]),
        chilled(
            "Winter's Chill does nothing to a creature paid {2}",
            &[
                Prop::GreenCreature,
                Prop::GreenWhiteCreature,
                Card::Forest,
                Card::Forest,
            ],
        )
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(Prop::GreenCreature),
            THEM.done_attacking(),
            ME.casts(CHILL),
            ME.x(1),
            THEM.chooses_number(2),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(18),
            THEM.controls(Prop::GreenCreature, 1),
            THEM.tapped(Card::Forest, 2),
        ]),
        // Player 0 may cast it with X at 0, which does nothing.
        chilled(
            "Winter's Chill for zero does nothing",
            &[Prop::GreenCreature],
        )
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(Prop::GreenCreature),
            ME.casts(CHILL),
            ME.x(0),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(18),
            THEM.controls(Prop::GreenCreature, 1),
        ]),
        // Its 2013-09-20 ruling, and the damage it prevents is that of one combat.
        Scenario::new("Winter's Chill is cast in a second combat and lasts for one")
            .interaction(&[Card::RelentlessAssault])
            .battlefield(P0, &MANY)
            .hand(
                P0,
                &[CHILL, Card::RelentlessAssault, Card::RelentlessAssault],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.casts(Card::RelentlessAssault),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                ME.casts(CHILL),
                ME.x(1),
                ME.chooses_number(1),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                ME.casts(Card::RelentlessAssault),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::Vanilla),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(18),
            ]),
    ];
}
