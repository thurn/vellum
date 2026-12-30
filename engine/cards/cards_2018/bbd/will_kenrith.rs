// Generated from the card store by `just card header`: notes go below the end marker.
//! Will Kenrith {4}{U}{U}
//! Legendary Planeswalker — Will, loyalty 4
//!
//! +2: Until your next turn, up to two target creatures each have base power and toughness 0/3 and
//! lose all abilities.
//! −2: Target player draws two cards. Until your next turn, instant, sorcery, and planeswalker
//! spells that player casts cost {2} less to cast.
//! −8: Target player gets an emblem with "Whenever you cast an instant or sorcery spell, copy it.
//! You may choose new targets for the copy."
//! Partner with Rowan Kenrith
//! Will Kenrith can be your commander.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static EMBLEM: CardDef = card(
    "Will Kenrith Emblem",
    &[Face::EMPTY
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
                .effect(&copy_spell(Objects::TriggeredOn)),
        ])
        .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])],
);

/// "Instant, sorcery, and planeswalker spells that player casts cost {2} less to cast."
static CHEAPER: RuleChange = RuleChange::spell_costs(
    target_player(),
    Filter::AnyOf(&[
        Filter::Types(Types::INSTANT),
        Filter::Types(Types::SORCERY),
        Filter::Types(Types::PLANESWALKER),
    ]),
    SpellCost::Less(2),
);

pub static CARD: CardDef = Printed::WillKenrith
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(3)),
                    Modification::LoseAllAbilities,
                ],
                Duration::UntilYourNextTurn,
            )),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                draw(target_player(), 2),
                change_rule(&CHEAPER, Duration::UntilYourNextTurn),
            ])),
        Ability::activated(Cost::loyalty(-8))
            .target(&TargetSpec::player())
            .effect(&get_emblem(target_player(), &EMBLEM)),
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Rowan Kenrith")),
        partner_with_trigger(&may(target_player(), &partner_with_search("Rowan Kenrith"))),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And]).with_duration_first()])
    .card()
    .creating(&[&EMBLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
