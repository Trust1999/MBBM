use crate::models::media::common::ersteller::ErstellerId;

pub struct FilmId {
    film_id: uuid::Uuid,
}

pub struct Film {
    film_id: FilmId,
    director: Option<ErstellerId>,
    teil: Option<usize>,
    laufzeit: Option<usize>,
}
