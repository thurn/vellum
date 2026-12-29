// Generated from the card store by `just card header`: notes go below the end marker.
//! Sygg, Wanderwine Wisdom {1}{U}
//! Legendary Creature — Merfolk Wizard, 2/2
//!
//! Sygg can't be blocked.
//! Whenever this creature enters or transforms into Sygg, Wanderwine Wisdom, target creature gains
//! "Whenever this creature deals combat damage to a player or planeswalker, draw a card" until end
//! of turn.
//! At the beginning of your first main phase, you may pay {W}. If you do, transform Sygg.
//!
//! Sygg, Wanderbrine Shield
//! Legendary Creature — Merfolk Rogue, 2/2
//!
//! Sygg can't be blocked.
//! Whenever this creature transforms into Sygg, Wanderbrine Shield, target creature you control
//! gains protection from each color until your next turn.
//! At the beginning of your first main phase, you may pay {U}. If you do, transform Sygg.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = modify(target(), &[Modification::grant(0)], Duration::EndOfTurn);

pub static CARD: CardDef = card_with_shape(
    Card::SyggWanderwineWisdom,
    PrintedShape::SyggWanderwineWisdom,
    &[
        Printed::SyggWanderwineWisdom
            .abilities(&[
                Ability::rule_change(&RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(Objects::This),
                    when: When::AsUsual,
                }),
                Ability::triggered(&Trigger::ENTERS)
                    .target(&TargetSpec::creature())
                    .effect(&JOINED_EFFECT_0),
                Ability::triggered(&Trigger::of(
                    TriggerEvent::Transforms,
                    vellum_card::Subject::This,
                ))
                .target(&TargetSpec::creature())
                .effect(&JOINED_EFFECT_0)
                .in_paragraph_before(),
                Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
                    &sequence(&[
                        may_pay(you(), mana("{W}")),
                        if_then(if_you_do(), &transform(this())),
                    ]),
                ),
            ])
            .wordings(&[Wording::of(1).refers(&[(1, Reference::Name), (2, Reference::Name)])])
            .grants(&[Ability::triggered(
                &Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_PLANESWALKER,
            )
            .effect(&draw(you(), 1))]),
        Printed::SyggWanderbrineShield
            .abilities(&[
                Ability::rule_change(&RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(Objects::This),
                    when: When::AsUsual,
                }),
                Ability::triggered(&Trigger::of(
                    TriggerEvent::Transforms,
                    vellum_card::Subject::This,
                ))
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ))
                .effect(&modify(
                    target(),
                    &[
                        Modification::AddProtection(Protection::Colors(Colors::WHITE)),
                        Modification::AddProtection(Protection::Colors(Colors::BLUE)),
                        Modification::AddProtection(Protection::Colors(Colors::BLACK)),
                        Modification::AddProtection(Protection::Colors(Colors::RED)),
                        Modification::AddProtection(Protection::Colors(Colors::GREEN)),
                    ],
                    Duration::UntilYourNextTurn,
                )),
                Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
                    &sequence(&[
                        may_pay(you(), mana("{U}")),
                        if_then(if_you_do(), &transform(this())),
                    ]),
                ),
            ])
            .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
