// Generated from the card store by `just card header`: notes go below the end marker.
//! Gideon, Ally of Zendikar {2}{W}{W}
//! Legendary Planeswalker — Gideon, loyalty 4
//!
//! +1: Until end of turn, Gideon becomes a 5/5 Human Soldier Ally creature with indestructible
//! that's still a planeswalker. Prevent all damage that would be dealt to him this turn.
//! 0: Create a 2/2 white Knight Ally creature token.
//! −4: You get an emblem with "Creatures you control get +1/+1."
// End of the generated card header.

use crate::prelude::*;
// Token printings as made by: Gideon, Ally of Zendikar
static KNIGHT_ALLY: CardDef = Token::KnightAllyToken.card();
pub static EMBLEM: CardDef = card(
    "Gideon, Ally of Zendikar Emblem",
    &[Face::EMPTY.abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])],
);

pub static CARD: CardDef = Printed::GideonAllyOfZendikar
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
                    Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Human),
                    Modification::AddSubtype(Subtype::Soldier),
                    Modification::AddSubtype(Subtype::Ally),
                ],
                Duration::EndOfTurn,
            ),
            prevent_damage(
                Recipients::Permanents(this()),
                Prevention::All,
                None,
                PreventSide::To,
                false,
            ),
        ])),
        Ability::activated(Cost::loyalty(0)).effect(&create_tokens(you(), &KNIGHT_ALLY, 1)),
        Ability::activated(Cost::loyalty(-4)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&KNIGHT_ALLY, &EMBLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GIDEON: &str = Card::GideonAllyOfZendikar;
    const PINGER: &str = Card::CunningSparkmage;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Gideon stays protected from a second source of damage")
        .interaction(&[PINGER])
        .battlefield(P0, &[GIDEON, PINGER, PINGER])
        .actions(&[
            ME.activates(GIDEON, 0),
            Resolve,
            ME.activates(PINGER, 0),
            ME.targets(GIDEON),
            Resolve,
            ME.activates(PINGER, 0),
            ME.targets(GIDEON),
            Resolve,
            ME.has_loyalty(GIDEON, 5),
        ])];
}
