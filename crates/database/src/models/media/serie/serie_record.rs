use crate::models::media::common::ersteller_record::ErstellerIdRecord;
use crate::models::media::serie::folge_record::FolgeRecord;

pub struct SerieIdRecord {
    serie_id: uuid::Uuid,
}

pub struct SerieRecord {
    serie_id: SerieIdRecord,
    director: Option<ErstellerIdRecord>,
    staffel: Option<usize>,
    folgen: Option<Vec<FolgeRecord>>,
    laufzeit: Option<usize>,
}
