use crate::models::common::nachname_record::NachnameRecord;
use crate::models::common::vorname_record::VornameRecord;

pub struct ErstellerIdRecord {
    ersteller_id: uuid::Uuid,
}

struct ErstellerRecord {
    ersteller_id: ErstellerIdRecord,
    vorname: Option<VornameRecord>,
    nachname: Option<NachnameRecord>,
    name: Option<String>,
}
