use crate::models::common::geschlecht_record::GeschlechtRecord;
use crate::models::common::nachname_record::NachnameRecord;
use crate::models::common::vorname_record::VornameRecord;

pub struct CharakterIdRecord {
    charakter_id: uuid::Uuid,
}

pub struct CharakterRecord {
    charakter_id: CharakterIdRecord,
    vorname: VornameRecord,
    nachname: NachnameRecord,
    geschlecht: GeschlechtRecord,
}
