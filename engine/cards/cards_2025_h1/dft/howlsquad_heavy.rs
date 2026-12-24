// Generated from the card store by `just card header`: notes go below the end marker.
//! Howlsquad Heavy {2}{R}
//! Creature — Goblin Mercenary, 2/3
//!
//! Start your engines!
//! Other Goblins you control have haste.
//! At the beginning of combat on your turn, create a 1/1 red Goblin creature token. That token
//! attacks this combat if able.
//! Max speed — {T}: Add {R} for each Goblin you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GOBLIN: CardDef = Token::GoblinToken.card();

static MUST_ATTACK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MustAttack(Objects::Those),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::HowlsquadHeavy
    .abilities(&[
        Ability::start_your_engines(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Goblin),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                create_tokens(you(), &GOBLIN, 1),
                Effect::ChangeRule {
                    rule: &MUST_ATTACK,
                    duration: Duration::EndOfCombat,
                },
            ]),
        ),
        Ability::max_speed(Ability::mana_of(
            Cost::TAP,
            &[Term::counted(
                ManaColor::Red,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Goblin),
                    Filter::Whose(&Players::You),
                ]))),
            )],
        )),
    ])
    .card()
    .creating(&[&GOBLIN]);
