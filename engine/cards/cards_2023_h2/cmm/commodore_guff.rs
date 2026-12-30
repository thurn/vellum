// Generated from the card store by `just card header`: notes go below the end marker.
//! Commodore Guff {1}{U}{R}{W}
//! Legendary Planeswalker — Guff, loyalty 5
//!
//! At the beginning of your end step, put a loyalty counter on another target planeswalker you
//! control.
//! +1: Create a 1/1 red Wizard creature token with "{T}: Add {R}. Spend this mana only to cast a
//! planeswalker spell."
//! −3: You draw X cards and Commodore Guff deals X damage to each opponent, where X is the number
//! of planeswalkers you control.
//! Commodore Guff can be your commander.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Commodore Guff
static WIZARD: CardDef = Token::WizardToken
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)).spent_only(&ManaRestriction {
            cast: Filter::Types(Types::PLANESWALKER),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])
    .card();

pub static CARD: CardDef = Printed::CommodoreGuff
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Whose(&Players::You),
                    ]),
                )
                .other(),
            )
            .effect(&add_counters(target(), CounterKind::Loyalty, 1)),
        Ability::activated(Cost::loyalty(1)).effect(&create_tokens(you(), &WIZARD, 1)),
        Ability::activated(Cost::loyalty(-3))
            .where_x()
            .effect(&sequence(&[
                Effect::Draw {
                    player: you(),
                    count: Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Whose(&Players::You),
                    ]))),
                },
                Effect::DealDamage {
                    to: Recipients::Players(each_opponent()),
                    amount: Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Whose(&Players::You),
                    ]))),
                },
            ])),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .wordings(&[Wording::of(2).says_you().joined(&[Join::And])])
    .card()
    .creating(&[&WIZARD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
