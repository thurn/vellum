// Generated from the card store by `just card header`: notes go below the end marker.
//! Tevesh Szat, Doom of Fools {4}{B}
//! Legendary Planeswalker — Szat, loyalty 4
//!
//! +2: Create two 0/1 black Thrull creature tokens.
//! +1: You may sacrifice another creature or planeswalker. If you do, draw two cards, then draw
//! another card if the sacrificed permanent was a commander.
//! −10: Gain control of all commanders. Put all commanders from the command zone onto the
//! battlefield under your control.
//! Tevesh Szat, Doom of Fools can be your commander.
//! Partner
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tevesh Szat, Doom of Fools
static THRULL: CardDef = Token::ThrullToken.card();

const IN_COMMAND_ZONE: Objects = Objects::All {
    zone: Zone::Command,
    filter: Filter::Commander,
};

pub static CARD: CardDef = Printed::TeveshSzatDoomOfFools
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&create_tokens(you(), &THRULL, 2)),
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            may(
                you(),
                &sacrifice_another(
                    you(),
                    Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                ),
            ),
            if_then(
                Condition::Did,
                &sequence(&[
                    draw(you(), 2),
                    if_then(
                        Condition::Is(sacrificed(), Filter::Commander),
                        &draw(you(), 1),
                    ),
                ]),
            ),
        ])),
        Ability::activated(Cost::loyalty(-10)).effect(&sequence(&[
            modify(
                permanents(Filter::Commander),
                &[Modification::Control],
                Duration::Indefinite,
            ),
            put_onto_battlefield(&onto_battlefield_under(IN_COMMAND_ZONE, you())),
        ])),
        Ability::commander_keyword(CommanderKeyword::CanBeYourCommander),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card()
    .creating(&[&THRULL]);
