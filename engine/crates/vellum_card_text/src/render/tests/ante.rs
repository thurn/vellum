//! The instructions of a game played for ante.

use crate::prelude::{
    Ability, AnteEffect, Cost, Effect, Filter, KeywordEffect, Objects, Players, TargetSpec, Types,
    Zone, choose_at_random, hand_of, reveal, sequence, target, target_player, those,
};
use crate::render::render_ability;

/// Jeweled Bird antes itself and takes back the rest: "Ante Jeweled Bird. ... put all other
/// cards you own from the ante into your graveyard".
#[test]
fn anting_and_taking_back_the_ante_say_what_moves() {
    static BOTH: Effect = sequence(&[
        Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::Ante(Objects::This))),
        Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::ReturnFromAnte {
            except: Objects::Those,
        })),
    ]);
    assert_eq!(
        render_ability(&Ability::activated(Cost::NONE).effect(&BOTH)),
        "{0}: Ante this permanent. Put all other cards you own from the ante into your graveyard."
    );
}

/// Darkpact says "that card" of the card in the ante that its controller now owns.
#[test]
fn a_new_owner_and_the_exchange_name_the_card_in_the_ante() {
    static IN_THE_ANTE: TargetSpec = TargetSpec::ante_card(Filter::Any);
    static BOTH: Effect = sequence(&[
        Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::BecomeOwner {
            player: Players::You,
            cards: target(),
        })),
        Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::ExchangeWithLibraryTop(
            target(),
        ))),
    ]);
    assert_eq!(
        render_ability(&Ability::spell().target(&IN_THE_ANTE).effect(&BOTH)),
        "You own target card in the ante. Exchange that card with the top card of your library."
    );
}

/// Tempest Efreet exchanges itself for a card revealed at random, and Timmerian Fiends for a
/// permanent, which is a card again once it is put into a graveyard.
#[test]
fn an_exchange_of_ownership_says_where_both_cards_go() {
    static ARTIFACT: TargetSpec = TargetSpec::permanent(Filter::Types(Types::ARTIFACT));
    static PERMANENT: Effect =
        Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::ExchangeOwnership {
            with: target(),
            to: Zone::Graveyard,
        }));
    static OPPONENT: TargetSpec = TargetSpec::opponent();
    static REVEALED: Effect = sequence(&[
        choose_at_random(hand_of(&target_player())),
        reveal(those()),
        Effect::Keyword(&KeywordEffect::Ante(&AnteEffect::ExchangeOwnership {
            with: those(),
            to: Zone::Hand,
        })),
    ]);
    assert_eq!(
        render_ability(
            &Ability::activated(Cost::NONE)
                .target(&OPPONENT)
                .effect(&REVEALED)
        ),
        "{0}: Target opponent reveals a card at random from their hand. Exchange ownership of the \
         revealed card and this permanent. Put the revealed card into your hand and this permanent \
         from anywhere into that player's graveyard. This change in ownership is permanent."
    );
    assert_eq!(
        render_ability(
            &Ability::activated(Cost::NONE)
                .target(&ARTIFACT)
                .effect(&PERMANENT)
        ),
        "{0}: Exchange ownership of that artifact and this permanent. Put the artifact card into \
         your graveyard and this permanent from anywhere into that player's graveyard. This change \
         in ownership is permanent."
    );
}
