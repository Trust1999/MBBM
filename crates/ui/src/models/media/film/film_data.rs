use crate::models::media::common::ersteller_data::ErstellerIdData;
pub struct FilmIdData {
    film_id: uuid::Uuid,
}

pub struct FilmData {
    film_id: Option<FilmIdData>,
    director: Option<ErstellerIdData>,
    teil: Option<usize>,
    laufzeit: Option<usize>,
}
