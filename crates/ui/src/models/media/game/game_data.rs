use crate::models::media::common::ersteller_data::ErstellerIdData;
use crate::models::media::game::game_genre_data::{GameGenreData, SubGameGenreData};

pub struct GameIdData {
    game_id: uuid::Uuid,
}

pub struct GameData {
    game_id: Option<GameIdData>,
    director: Option<ErstellerIdData>,
    game_genres: Option<Vec<GameGenreData>>,
    sub_game_genre: Option<Vec<SubGameGenreData>>,
    spielzeit: Option<usize>,
}
