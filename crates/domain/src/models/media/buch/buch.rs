use crate::models::media::buch::buch_type::BuchType;
use crate::models::media::buch::kapitel::Kapitel;
use crate::models::media::common::ersteller::ErstellerId;
use crate::models::media::common::media::MediaId;

pub struct BuchId {
    buch_id: uuid::Uuid,
}

pub struct Buch {
    media: MediaId,
    buch_id: BuchId,
    author_id: ErstellerId,
    band: Option<usize>,
    kapitel: Option<Kapitel>,
    typ: BuchType,
    isbn: Option<String>,
}
