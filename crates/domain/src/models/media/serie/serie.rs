use crate::models::media::common::ersteller::ErstellerId;
use crate::models::media::serie::folge::Folge;

pub struct SerieId {
    serie_id: uuid::Uuid,
}

pub struct Serie {
    serie_id: SerieId,
    director: Option<ErstellerId>,
    staffel: Option<usize>,
    folgen: Option<Vec<Folge>>,
    laufzeit: Option<usize>,
}
