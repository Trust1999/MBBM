use crate::models::media::common::ersteller::ErstellerId;
use crate::models::media::game::game_genre::{GameGenre, SubGameGenre};

pub struct GameId {
    game_id: uuid::Uuid,
}

pub struct Game {
    game_id: GameId,
    director: Option<ErstellerId>,
    game_genres: Option<Vec<GameGenre>>,
    sub_game_genre: Option<Vec<SubGameGenre>>,
    teil: Option<usize>,
    laufzeit: Option<usize>,
}
