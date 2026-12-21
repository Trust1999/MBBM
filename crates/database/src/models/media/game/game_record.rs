use crate::models::media::common::ersteller_record::ErstellerIdRecord;
use crate::models::media::game::game_genre_record::{GameGenreRecord, SubGameGenreRecord};

pub struct GameIdRecord {
    game_id: uuid::Uuid,
}

pub struct GameRecord {
    game_id: GameIdRecord,
    director: Option<ErstellerIdRecord>,
    game_genres: Option<Vec<GameGenreRecord>>,
    sub_game_genre: Option<Vec<SubGameGenreRecord>>,
    spielzeit: Option<usize>,
}
