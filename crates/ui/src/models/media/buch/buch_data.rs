use crate::models::media::buch::buch_type_data::BuchTypeData;
use crate::models::media::buch::kapitel_data::KapitelData;
use crate::models::media::common::ersteller_data::ErstellerIdData;
use crate::models::media::common::media_data::MediaIdData;
pub struct BuchIdData {
    buch_id: uuid::Uuid,
}

pub struct BuchData {
    media: Option<MediaIdData>,
    buch_id: Option<BuchIdData>,
    author_id: Option<ErstellerIdData>,
    band: Option<usize>,
    kapitel: Option<Vec<KapitelData>>,
    typ: Option<BuchTypeData>,
    isbn: Option<String>,
}
