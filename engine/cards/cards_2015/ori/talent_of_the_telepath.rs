// Generated from the card store by `just card header`: notes go below the end marker.
//! Talent of the Telepath {2}{U}{U}
//! Sorcery
//!
//! Target opponent reveals the top seven cards of their library. You may cast an instant or sorcery
//! spell from among them without paying its mana cost. Then that player puts the rest into their
//! graveyard.
//! Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, you may
//! cast up to two instant and/or sorcery spells from among the revealed cards instead of one.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TERMS: CastTerms =
    CastTerms::FREE.spells(&Filter::Types(Types::INSTANT.union(Types::SORCERY)));

pub static CARD: CardDef = Printed::TalentOfTheTelepath
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            Effect::Reveal(Objects::LibraryTop {
                players: &target_player(),
                count: &Amount::Fixed(7),
            }),
            if_else(
                spell_mastery(),
                &may_cast_up_to_on(you(), Objects::LookedAt, &TERMS, 2),
                &may_cast_up_to_on(you(), Objects::LookedAt, &TERMS, 1),
            ),
            put_into_graveyard(Objects::LookedAt),
        ]))])
    .flavor_words(&[FlavorWord::instead_if(0, "Spell mastery")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TALENT: &str = Card::TalentOfTheTelepath;
    const GIANT: &str = Card::BonecrusherGiant;

    pub const SCENARIOS: &[Scenario] = &[
        // Stomp is an instant although the card that has it is a creature card.
        Scenario::new("Talent of the Telepath casts Stomp from the opponent's library")
            .hand(P0, &[TALENT])
            .battlefield(P0, &[Card::Island; 4])
            .library(P1, &[GIANT, Card::Forest, Card::Forest])
            .interaction(&[GIANT])
            .actions(&[
                ME.casts(TALENT),
                Resolve,
                ME.answers(
                    DecisionKind::CastOffer,
                    Pick::Cast {
                        card: GIANT,
                        face: FaceIx::BACK,
                        costs: Castings::NONE,
                    },
                ),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(18),
                THEM.has(Zone::Exile, GIANT, 1),
                THEM.has(Zone::Graveyard, Card::Forest, 2),
            ]),
    ];
}
