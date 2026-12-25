// Generated from the card store by `just card header`: notes go below the end marker.
//! Nahiri, the Unforgiving {1}{R}{R/W/P}{W}
//! Legendary Planeswalker — Nahiri, loyalty 5
//!
//! Compleated ({R/W/P} can be paid with {R}, {W}, or 2 life. If life was paid, this planeswalker
//! enters with two fewer loyalty counters.)
//! +1: Until your next turn, up to one target creature attacks a player each combat if able.
//! +1: Discard a card, then draw a card.
//! 0: Exile target creature or Equipment card with mana value less than Nahiri's loyalty from your
//! graveyard. Create a token that's a copy of it. That token gains haste. Exile it at the beginning
//! of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ATTACKS_A_PLAYER: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::AttacksPlayerIfAble(target()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::NahiriTheUnforgiving
    .abilities(&[
        Ability::compleated(),
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::creature().range(0, 1))
            .effect(&change_rule(&ATTACKS_A_PLAYER, Duration::UntilYourNextTurn)),
        Ability::activated(Cost::loyalty(1))
            .effect(&sequence(&[discard(you(), 1), draw(you(), 1)])),
        Ability::activated(Cost::loyalty(0))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::AnyOf(&[creature(), Filter::Subtype(Subtype::Equipment)]),
                    Filter::stat(
                        Stat::ManaValue,
                        Comparison::LessThan,
                        StatValue::Amount(&Amount::Counters(Objects::This, CounterKind::Loyalty)),
                    ),
                    yours(),
                ]),
            ))
            .effect(&sequence(&[
                exile(target()),
                create_copy(you(), those()),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(4, those()),
            ])),
        // The delayed ability of the 0 ability.
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
