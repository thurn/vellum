//! A card and the top of its owner's library shuffled together and put back on top
//! ([`KeywordEffect::ShuffleIntoTop`](vellum_card::KeywordEffect::ShuffleIntoTop)).

use vellum_card::{Amount, Objects};

use crate::card::Stop;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::Reason;
use crate::state::Zone;
use crate::zones;

/// "Exile [card] and the top [count] cards of your library in a face-down pile. If you do,
/// shuffle that pile and put it back on top of your library." The cards are exiled face down
/// (see CR 406.3) as one move, then go back in an order no player knows (see CR 401.4). The
/// card must still be in a graveyard, or nothing is exiled. A library with fewer than `count`
/// cards gives all it has (see CR 609.3). A card a replacement kept out of exile ends the
/// instruction, as "if you do" says (see CR 608.2c).
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    card: Objects,
    count: Amount,
) -> Result<Outcome<L>, Stop> {
    let player = run.resolution().controller();
    let count = run.scene().count_amount(count)?;
    let found = run.scene().objects(card);
    let s = &*run.resolving().0.state;
    let card = s.only_cards(found & s.in_zone(Zone::Graveyard));
    let top = zones::library::top(s, player, count);
    if card.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let pile = card | top;
    let game = run.game();
    zones::exile_face_down_by(game, player, pile, Reason::Exile)?;
    let exiled = game.state.in_zone(Zone::Exile);
    if !(card & !exiled).is_empty() {
        return Ok(Outcome::NOTHING);
    }
    zones::library::put_on_top_in_random_order(game, player, pile & exiled)?;
    Ok(Outcome::NOTHING)
}
