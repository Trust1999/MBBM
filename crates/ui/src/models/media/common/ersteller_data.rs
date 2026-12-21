use crate::models::common::nachname_data::NachnameData;
use crate::models::common::vorname_data::VornameData;

pub struct ErstellerIdData {
    ersteller_id: uuid::Uuid,
}

struct ErstellerData {
    ersteller_id: ErstellerIdData,
    vorname: Option<VornameData>,
    nachname: Option<NachnameData>,
    name: Option<String>,
}
