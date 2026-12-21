use crate::models::common::nachname_data::NachnameData;
use crate::models::common::vorname_data::VornameData;
use crate::models::media::common::geschlecht_data::GeschlechtData;

pub struct CharakterIdData {
    charakter_id: uuid::Uuid,
}

pub struct CharakterData {
    charakter_id: Option<CharakterIdData>,
    vorname: Option<VornameData>,
    nachname: Option<NachnameData>,
    geschlecht: Option<GeschlechtData>,
}
