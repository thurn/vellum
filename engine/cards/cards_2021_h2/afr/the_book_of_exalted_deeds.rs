// Generated from the card store by `just card header`: notes go below the end marker.
//! The Book of Exalted Deeds {W}{W}{W}
//! Legendary Artifact — Book
//!
//! At the beginning of your end step, if you gained 3 or more life this turn, create a 3/3 white
//! Angel creature token with flying.
//! {W}{W}{W}, {T}, Exile The Book of Exalted Deeds: Put an enlightened counter on target Angel. It
//! gains "You can't lose the game and your opponents can't win the game." Activate only as a
//! sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Book of Exalted Deeds
static ANGEL: CardDef = Token::AngelToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::TheBookOfExaltedDeeds
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(3),
            ))
            .effect(&create_tokens(you(), &ANGEL, 1)),
        Ability::activated(Cost::of(
            mana("{W}{W}{W}"),
            &[CostPart::TAP, CostPart::This(CostAction::Exile)],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Angel),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::Enlightened, 1),
            modify(
                target(),
                &[Modification::grant(0), Modification::grant(1)],
                Duration::Indefinite,
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .grants(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::CANT_LOSE_GAME),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachOpponent,
            what: Governed::Player(PlayerRules::CANT_WIN_GAME),
            when: When::AsUsual,
        }),
    ])
    .card()
    .creating(&[&ANGEL]);
