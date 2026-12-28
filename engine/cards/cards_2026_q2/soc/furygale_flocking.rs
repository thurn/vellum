// Generated from the card store by `just card header`: notes go below the end marker.
//! Furygale Flocking {8}{R}{R}
//! Sorcery
//!
//! This spell costs {1} less to cast for each instant and sorcery card in your graveyard.
//! For each opponent, create two 3/3 blue and red Elemental creature tokens with flying that attack
//! that opponent this turn if able. They gain haste until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Furygale Flocking
static ELEMENTAL: CardDef = Token::ElementalTokenUr33
    .keywords(Keywords::FLYING)
    .card();

static MUST_ATTACK_THAT_PLAYER: RuleChange = RuleChange {
    players: Players::ThatPlayer,
    what: Governed::AttacksPlayerIfAble(those()),
    when: When::AsUsual,
};

static FLOCK_STEPS: [Effect; 3] = [
    create_tokens(you(), &ELEMENTAL, 2),
    change_rule(&MUST_ATTACK_THAT_PLAYER, Duration::EndOfTurn),
    modify(
        those(),
        &[Modification::AddKeywords(Keywords::HASTE)],
        Duration::EndOfTurn,
    ),
];
static FLOCK: Effect = sequence(&FLOCK_STEPS);

pub static CARD: CardDef = Printed::FurygaleFlocking
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            ))),
        ))
        .on_the_stack(),
        Ability::spell().effect(&for_each_player(Players::EachOpponent, &FLOCK)),
    ])
    .card()
    .creating(&[&ELEMENTAL]);
