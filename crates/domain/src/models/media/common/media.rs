use crate::models::common::datum::Datum;
use crate::models::media::common::bewertung::Bewertung;
use crate::models::media::common::cover_bild::CoverBild;
use crate::models::media::common::genre::{Genre, SubGenre, Tags};
use crate::models::media::common::status::Status;
use crate::models::media::welt::welt::WeltId;
use crate::models::user::user::UserId;

pub struct MediaId {
    media_id: uuid::Uuid,
}

pub struct Media {
    media_id: MediaId,
    user_id: UserId,
    bild: Option<CoverBild>,
    title: String,
    alternative_title: Option<Vec<String>>,
    erscheinungsdatum: Option<Datum>,
    sprache: Option<String>,
    genre: Option<Vec<Genre>>,
    sub_genre: Option<Vec<SubGenre>>,
    tags: Option<Vec<Tags>>,
    fsk: Option<usize>,
    status: Status,
    bewertung: Option<Bewertung>,
    quelle: Option<String>,
    verwand: Option<Vec<MediaId>>,
    welt: Option<Vec<WeltId>>,
}
