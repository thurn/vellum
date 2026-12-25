// Generated from the card store by `just card header`: notes go below the end marker.
//! Jaya, Fiery Negotiator {2}{R}{R}
//! Legendary Planeswalker — Jaya, loyalty 4
//!
//! +1: Create a 1/1 red Monk creature token with prowess.
//! −1: Exile the top two cards of your library. Choose one of them. You may play that card this
//! turn.
//! −2: Choose target creature an opponent controls. Whenever you attack this turn, Jaya deals
//! damage equal to the number of attacking creatures to that creature.
//! −8: You get an emblem with "Whenever you cast a red instant or sorcery spell, copy it twice. You
//! may choose new targets for the copies."
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Jaya, Fiery Negotiator
static MONK: CardDef = Token::MonkToken.abilities(&[Ability::prowess()]).card();
const TRIGGER_1: Trigger = Trigger::casts(
    Players::You,
    const { Filter::All(&[instant_or_sorcery(), Filter::Colors(Colors::RED)]) },
);
pub static EMBLEM: CardDef = card(
    "Jaya, Fiery Negotiator Emblem",
    &[Face::EMPTY.abilities(&[Ability::triggered(&TRIGGER_1)
        .effect(&copy_spell_times(Objects::TriggeredOn, Amount::Fixed(2)))])],
);

pub static CARD: CardDef = Printed::JayaFieryNegotiator
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&create_tokens(you(), &MONK, 1)),
        Ability::activated(Cost::loyalty(-1)).effect(&sequence(&[
            exile(top_of_library(&you(), 2)),
            choose(you(), those(), Prompt::new(Purpose::Choose).most(1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played(),
            ),
        ])),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&delay_with(4, target())),
        Ability::activated(Cost::loyalty(-8)).effect(&get_emblem(you(), &EMBLEM)),
        Ability::triggered(&Trigger::attack(Players::You).until(Duration::EndOfTurn)).effect(
            &Effect::DealDamage {
                to: Recipients::Permanents(carried_object()),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                ]))),
            },
        ),
    ])
    .wordings(&[Wording::of(3)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&MONK, &EMBLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
