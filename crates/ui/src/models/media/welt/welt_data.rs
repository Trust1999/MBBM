use crate::models::media::welt::charakter_data::CharakterData;
use crate::models::media::welt::extra_information_data::ExtraInformationData;
use crate::models::media::welt::orte_data::OrtData;

pub struct WeltIdData {
    welt_id: uuid::Uuid,
}

pub struct Welt {
    welt_id: WeltIdData,
    charaktere: Option<Vec<CharakterData>>,
    orte: Option<Vec<OrtData>>,
    extra_informationen: Option<Vec<ExtraInformationData>>,
}
