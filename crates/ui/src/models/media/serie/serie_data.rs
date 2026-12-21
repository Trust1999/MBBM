use crate::models::media::common::ersteller_data::ErstellerIdData;
use crate::models::media::serie::folge_record::FolgeData;

pub struct SerieIdData {
    serie_id: uuid::Uuid,
}

pub struct SerieData {
    serie_id: Option<SerieIdData>,
    director: Option<ErstellerIdData>,
    staffel: Option<usize>,
    folgen: Option<Vec<FolgeData>>,
    laufzeit: Option<usize>,
}
