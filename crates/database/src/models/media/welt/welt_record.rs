use crate::models::media::welt::charakter_record::CharakterRecord;
use crate::models::media::welt::extra_information_record::ExtraInformationRecord;
use crate::models::media::welt::orte_record::OrtRecord;

pub struct WeltIdRecord {
    welt_id: uuid::Uuid,
}

pub struct WeltRecord {
    welt_id: WeltIdRecord,
    charaktere: Option<Vec<CharakterRecord>>,
    orte: Option<Vec<OrtRecord>>,
    extra_informationen: Option<Vec<ExtraInformationRecord>>,
}
