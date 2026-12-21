use crate::models::media::common::ersteller_record::ErstellerIdRecord;
pub struct FilmIdRecord {
    film_id: uuid::Uuid,
}

pub struct FilmRecord {
    film_id: FilmIdRecord,
    director: Option<ErstellerIdRecord>,
    teil: Option<usize>,
    laufzeit: Option<usize>,
}
