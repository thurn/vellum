// Generated from the card store by `just card header`: notes go below the end marker.
//! Zariel, Archduke of Avernus {2}{R}{R}
//! Legendary Planeswalker — Zariel, loyalty 4
//!
//! +1: Creatures you control get +1/+0 and gain haste until end of turn.
//! 0: Create a 1/1 red Devil creature token with "When this token dies, it deals 1 damage to any
//! target."
//! −6: You get an emblem with "At the end of the first combat phase on your turn, untap target
//! creature you control. After this phase, there is an additional combat phase."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Zariel, Archduke of Avernus
static DEVIL: CardDef = Token::DevilToken
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();

static EMBLEM: CardDef = card(
    "Zariel, Archduke of Avernus Emblem",
    &[Face::EMPTY.abilities(&[Ability::triggered(&Trigger::step(
        TurnStep::EndOfCombat,
        Players::You,
    ))
    .only_if(&Condition::FirstOfTurn(TurnStep::BeginningOfCombat))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    ))
    .effect(&sequence(&[
        Effect::Untap(target()),
        Effect::Turn(TurnEffect::AdditionalPhases {
            after: TurnPhase::Combat,
            phases: &[TurnPhase::Combat],
            only: None,
        }),
    ]))])],
);

pub static CARD: CardDef = Printed::ZarielArchdukeOfAvernus
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::loyalty(0)).effect(&create_tokens(you(), &DEVIL, 1)),
        Ability::activated(Cost::loyalty(-6)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&DEVIL, &EMBLEM]);
