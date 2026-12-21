use crate::models::common::datum_data::DatumData;
use crate::models::media::common::bewertung_data::BewertungData;
use crate::models::media::common::cover_bild_data::CoverBildData;
use crate::models::media::common::genre_data::{GenreData, SubGenreData, TagsData};
use crate::models::media::common::status_data::StatusData;
use crate::models::media::welt::welt_data::WeltIdData;
use crate::models::user::user_data::UserIdData;

pub struct MediaIdData {
    media_id: uuid::Uuid,
}

pub struct MediaData {
    media_id: Option<MediaIdData>,
    user_id: Option<UserIdData>,
    bild: Option<CoverBildData>,
    title: Option<String>,
    alternative_title: Option<Vec<String>>,
    erscheinungsdatum: Option<DatumData>,
    sprache: Option<String>,
    fsk: Option<usize>,
    genre: Option<Vec<GenreData>>,
    sub_genre_data: Option<Vec<SubGenreData>>,
    tags: Option<Vec<TagsData>>,
    status: Option<StatusData>,
    bewertung: Option<BewertungData>,
    quelle: Option<String>,
    verwand: Option<Vec<MediaIdData>>,
    welt: Option<Vec<WeltIdData>>,
}
