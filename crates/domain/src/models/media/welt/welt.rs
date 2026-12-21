use crate::models::media::welt::charakter::Charakter;
use crate::models::media::welt::extra_information::ExtraInformation;
use crate::models::media::welt::orte::Ort;

pub struct WeltId {
    welt_id: uuid::Uuid,
}

pub struct Welt {
    welt_id: WeltId,
    charaktere: Option<Vec<Charakter>>,
    orte: Option<Vec<Ort>>,
    extra_informationen: Option<Vec<ExtraInformation>>,
}
