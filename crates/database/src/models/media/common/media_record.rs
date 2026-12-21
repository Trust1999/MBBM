use crate::models::common::datum_record::DatumRecord;
use crate::models::media::common::bewertung_record::BewertungRecord;
use crate::models::media::common::cover_bild_record::CoverBildRecord;
use crate::models::media::common::genre_record::{GenreRecord, SubGenreRecord, TagsRecord};
use crate::models::media::common::status_record::StatusRecord;
use crate::models::media::welt::welt_record::WeltIdRecord;
use crate::models::user::user_record::UserIdRecord;

pub struct MediaIdRecord {
    media_id: uuid::Uuid,
}

pub struct MediaRecord {
    media_id: MediaIdRecord,
    user_id: UserIdRecord,
    bild: Option<CoverBildRecord>,
    title: String,
    alternative_title: Option<Vec<String>>,
    erscheinungsdatum: Option<DatumRecord>,
    sprache: Option<String>,
    fsk: Option<usize>,
    genre: Option<Vec<GenreRecord>>,
    sub_genre_record: Option<Vec<SubGenreRecord>>,
    tags: Option<Vec<TagsRecord>>,
    status: StatusRecord,
    bewertung: Option<BewertungRecord>,
    quelle: Option<String>,
    verwand: Option<Vec<MediaIdRecord>>,
    welt: Option<Vec<WeltIdRecord>>,
}
