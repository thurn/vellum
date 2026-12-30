// Generated from the card store by `just card header`: notes go below the end marker.
//! Elminster {3}{W}{U}
//! Legendary Planeswalker — Elminster, loyalty 5
//!
//! Whenever you scry, the next instant or sorcery spell you cast this turn costs {X} less to cast,
//! where X is the number of cards looked at while scrying this way.
//! +2: Draw a card, then scry 2.
//! −3: Exile the top card of your library. Create a number of 1/1 blue Faerie Dragon creature
//! tokens with flying equal to that card's mana value.
//! Elminster can be your commander.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Elminster
static FAERIE_DRAGON: CardDef = Token::FaerieDragonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::Elminster
    .abilities(&[
        Ability::triggered(&Trigger::scries(Players::You)).effect(&change_rule(
            &RuleChange::spell_costs(
                Players::You,
                instant_or_sorcery(),
                SpellCost::NextLessBy(&Amount::Carried),
            ),
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::loyalty(2)).effect(&sequence(&[draw(you(), 1), scry(you(), 2)])),
        Ability::activated(Cost::loyalty(-3)).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            create_tokens_arriving(
                you(),
                &FAERIE_DRAGON,
                Amount::ManaValue(those()),
                Arrival::NONE,
            ),
        ])),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
    ])
    .wordings(&[
        Wording::of(1).joined(&[Join::Then]),
        Wording::of(2).refers(&[(0, Reference::That(ReferenceNoun::Card))]),
    ])
    .card()
    .creating(&[&FAERIE_DRAGON]);
