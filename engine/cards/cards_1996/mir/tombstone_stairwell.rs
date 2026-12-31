// Generated from the card store by `just card header`: notes go below the end marker.
//! Tombstone Stairwell {2}{B}{B}
//! World Enchantment
//!
//! Cumulative upkeep {1}{B} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! At the beginning of each upkeep, if this enchantment is on the battlefield, each player creates
//! a 2/2 black Zombie creature token with haste named Tombspawn for each creature card in their
//! graveyard.
//! At the beginning of each end step and when this enchantment leaves the battlefield, destroy all
//! tokens created with this enchantment. They can't be regenerated.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TOMBSPAWN: CardDef = Token::Tombspawn.keywords(Keywords::HASTE).card();

/// "For each creature card in their graveyard."
static THEIR_DEAD: Objects = cards_in(
    Zone::Graveyard,
    &Players::ThatPlayer,
    Filter::Types(Types::CREATURE),
);

pub static CARD: CardDef = Printed::TombstoneStairwell
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}{B}"))),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .only_if(&Condition::OnBattlefield(this()))
            .effect(&for_each_player(
                each_player(),
                &create_tokens_arriving(
                    that_player(),
                    &TOMBSPAWN,
                    Amount::Count(&THEIR_DEAD),
                    Arrival::NONE,
                ),
            )),
        Ability::triggered(
            &Trigger::step(TurnStep::End, Players::EachPlayer).also(&Trigger::LEAVES),
        )
        .effect(&destroy_without_regeneration(permanents(Filter::All(&[
            Filter::Token,
            Filter::CreatedWithThis,
        ])))),
    ])
    .card()
    .creating(&[&TOMBSPAWN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STAIRWELL: &str = Card::TombstoneStairwell;
    const CREATURE: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "each player gets a Tombspawn for each creature card of theirs until the end step",
    )
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[STAIRWELL])
    .graveyard(P0, &[CREATURE, CREATURE])
    .graveyard(P1, &[CREATURE])
    .actions(&[
        advance_to(2, TurnStep::Upkeep),
        Resolve,
        ME.controls("Tombspawn", 2),
        THEM.controls("Tombspawn", 1),
        advance_to(2, TurnStep::BeginningOfCombat),
        THEM.passes(),
        THEM.done_attacking(),
        advance_to(2, TurnStep::End),
        Resolve,
        ME.controls("Tombspawn", 0),
        THEM.controls("Tombspawn", 0),
    ])];
}
