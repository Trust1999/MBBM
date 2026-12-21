use crate::models::media::buch::buch_type_record::BuchTypeRecord;
use crate::models::media::buch::kapitel_record::KapitelRecord;
use crate::models::media::common::ersteller_record::ErstellerIdRecord;
use crate::models::media::common::media_record::MediaIdRecord;
pub struct BuchIdRecord {
    buch_id: uuid::Uuid,
}

pub struct BuchRecord {
    media: MediaIdRecord,
    buch_id: BuchIdRecord,
    author_id: ErstellerIdRecord,
    band: Option<usize>,
    kapitel: Vec<KapitelRecord>,
    typ: BuchTypeRecord,
    isbn: Option<String>,
}
